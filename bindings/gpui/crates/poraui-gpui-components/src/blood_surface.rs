//! Blood-canonical POD display-list painter, `NativeSlot` mounter, and
//! interactive host event forwarder for GPUI.
//!
//! Paints a [`poraui_surface_rs::Frame`] emitted by Blood's canonical
//! `poraui.surface_ffi` (`Quad`, `Tri`, `Stroke`, `TextRun`, `ClipRect`,
//! `NativeSlotRect`, `A11yNode`, UTF-8 text & names) directly onto GPUI's
//! native GPU painter (`Window::paint_quad`, `Window::paint_path`,
//! `Window::text_system().shape_line`, and `Window::with_content_mask`) with
//! proper base/overlay Z-ordering, mounts host-owned native GPUI children into
//! Blood-computed `NativeSlot` clip bounds with isolated input, and forwards
//! real GPUI mouse, wheel, and keyboard events into Blood.

pub use poraui_surface_rs as surface;
#[cfg(feature = "blood-surface-ffi")]
pub use poraui_surface_rs::ffi::LiveBloodSurface;
pub use poraui_surface_rs::BloodInput;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    bounds, canvas, div, point, prelude::*, px, size, AnyElement, App, BorderStyle, Bounds,
    ContentMask, Corners, Edges, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent,
    Modifiers, MouseButton, PathBuilder, Pixels, Point, RenderOnce, Rgba, TextAlign,
    TextRun as GpuiRun, Window,
};
use poraui_surface_rs::{keys, Frame, NativeSlotRect, Quad, Stroke, TextRun, Tri};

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
                    if (1..=35).contains(&n) {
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
    let fill_rgba = q.fill_srgb();
    let border_rgba = q.border_srgb();
    let has_fill = fill_rgba[3] > 0.001;
    let has_border = q.border_w > 0.0 && border_rgba[3] > 0.001;
    if !has_fill && !has_border {
        return;
    }

    let b = rect_to_bounds(origin, q.rect);
    let corners = Corners {
        top_left: px(q.radii[0]),
        top_right: px(q.radii[1]),
        bottom_right: px(q.radii[2]),
        bottom_left: px(q.radii[3]),
    };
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
    let p0 = point(origin.x + px(st.p0[0]), origin.y + px(st.p0[1]));
    let ctrl = point(origin.x + px(st.ctrl[0]), origin.y + px(st.ctrl[1]));
    let p1 = point(origin.x + px(st.p1[0]), origin.y + px(st.p1[1]));
    builder.move_to(p0);
    if st.kind == 1 || st.kind == 2 {
        builder.curve_to(p1, ctrl);
    } else {
        builder.line_to(p1);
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
/// [`NativeSlotRect`] bounds, and forwards pointer, wheel, and keyboard input.
#[must_use]
#[derive(IntoElement)]
pub struct BloodSurfaceView {
    frame: Frame,
    focus_handle: Option<FocusHandle>,
    on_input: Option<InputCallback>,
    slots: Vec<(u32, AnyElement)>,
}

impl BloodSurfaceView {
    /// Construct a GPUI view backed by a Blood-canonical POD [`Frame`].
    pub fn new(frame: Frame) -> Self {
        Self {
            frame,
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
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let w = px(self.frame.width.max(1.0));
        let h = px(self.frame.height.max(1.0));
        let origin_cell = Rc::new(Cell::new(point(px(0.0), px(0.0))));
        let paint_origin = Rc::clone(&origin_cell);
        let has_overlay_primitives = self.frame.quads.iter().any(Quad::is_overlay);
        let frame_rc = Rc::new(self.frame);
        let base_frame = Rc::clone(&frame_rc);

        // 1. Base Blood paint layer (non-overlay quads, tris, strokes, base text runs).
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
                    paint_tri(origin, tri, window);
                }
                for st in &base_frame.strokes {
                    paint_stroke(origin, &base_frame, st, window);
                }
                for run in &base_frame.runs {
                    if !base_frame.is_run_in_overlay(run) {
                        paint_text_run(origin, &base_frame, run, window, cx);
                    }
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

        if let Some(ref handle) = self.focus_handle {
            root = root.track_focus(handle);
        }

        if let Some(cb) = self.on_input {
            let pressed = Rc::new(Cell::new(false));
            let move_cb = Rc::clone(&cb);
            let move_origin = Rc::clone(&origin_cell);
            let down_cb = Rc::clone(&cb);
            let down_origin = Rc::clone(&origin_cell);
            let down_focus = self.focus_handle.clone();
            let down_pressed = Rc::clone(&pressed);
            let up_cb = Rc::clone(&cb);
            let up_origin = Rc::clone(&origin_cell);
            let up_pressed = Rc::clone(&pressed);
            let up_out_cb = Rc::clone(&cb);
            let up_out_origin = Rc::clone(&origin_cell);
            let up_out_pressed = pressed;
            let scroll_cb = Rc::clone(&cb);
            let key_cb = cb;
            let key_focus = self.focus_handle.clone();

            root = root
                .on_mouse_move(move |ev, window, cx| {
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
                    down_pressed.set(true);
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
                .on_mouse_up(MouseButton::Left, move |ev, window, cx| {
                    up_pressed.set(false);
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
                })
                .on_mouse_up_out(MouseButton::Left, move |ev, window, cx| {
                    if up_out_pressed.replace(false) {
                        let o = up_out_origin.get();
                        up_out_cb(
                            BloodInput::PointerUp {
                                x: f32::from(ev.position.x - o.x),
                                y: f32::from(ev.position.y - o.y),
                                mods: gpui_mods_to_blood(ev.modifiers),
                            },
                            window,
                            cx,
                        );
                    }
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

        // Partition host NativeSlot children into base vs overlay layers.
        let mut overlay_slots = Vec::new();
        for (slot_id, child) in self.slots {
            if let Some(slot_rect) = frame_rc.slots.iter().find(|s| s.slot_id == slot_id) {
                if slot_rect.is_overlay() {
                    overlay_slots.push((slot_rect.clone(), child));
                } else if let Some(mounted) = mount_native_slot(slot_rect, child) {
                    root = root.child(mounted);
                }
            }
        }

        // 3. Overlay Blood paint layer (sits above non-overlay NativeSlots!).
        if has_overlay_primitives {
            let overlay_frame = Rc::clone(&frame_rc);
            let overlay_layer = canvas(
                move |b, _, _| b,
                move |b, _, window, cx| {
                    let origin = b.origin;
                    for q in &overlay_frame.quads {
                        if q.is_overlay() {
                            paint_quad(origin, q, window);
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
