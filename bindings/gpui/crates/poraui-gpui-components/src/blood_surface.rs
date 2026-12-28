//! Phase 1 Blood-canonical POD display-list painter for GPUI.
//!
//! Paints a [`poraui_surface_rs::Frame`] emitted by Blood's canonical
//! `poraui.surface_ffi` (`Quad`, `Tri`, `Stroke`, `TextRun`, `ClipRect`,
//! `A11yNode`, UTF-8 text & names) directly onto GPUI's native GPU painter
//! (`Window::paint_quad`, `Window::paint_path`, `Window::text_system().shape_line`,
//! and `Window::with_content_mask`) without duplicating component logic.

pub use poraui_surface_rs as surface;

use gpui::{
    bounds, canvas, point, prelude::*, px, size, App, BorderStyle, Bounds, ContentMask, Corners,
    Edges, FontWeight, Hsla, IntoElement, PathBuilder, Pixels, RenderOnce, Rgba, TextAlign,
    TextRun as GpuiRun, Window,
};
use poraui_surface_rs::{Frame, Quad, Stroke, TextRun, Tri};

fn srgb_to_hsla(rgba: [f32; 4]) -> Hsla {
    Rgba {
        r: rgba[0],
        g: rgba[1],
        b: rgba[2],
        a: rgba[3],
    }
    .into()
}

fn rect_to_bounds(origin: gpui::Point<Pixels>, r: [f32; 4]) -> Bounds<Pixels> {
    bounds(
        point(origin.x + px(r[0]), origin.y + px(r[1])),
        size(px(r[2].max(0.0)), px(r[3].max(0.0))),
    )
}

fn paint_quad(origin: gpui::Point<Pixels>, q: &Quad, window: &mut Window) {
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

fn paint_tri(origin: gpui::Point<Pixels>, tri: &Tri, window: &mut Window) {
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

fn paint_stroke(origin: gpui::Point<Pixels>, frame: &Frame, st: &Stroke, window: &mut Window) {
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
    origin: gpui::Point<Pixels>,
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

/// GPUI component that paints a complete Blood-canonical [`Frame`] directly on
/// GPUI's native GPU pipeline.
#[derive(IntoElement)]
pub struct BloodSurfaceView {
    frame: Frame,
}

impl BloodSurfaceView {
    /// Construct a GPUI view backed by a Blood-canonical POD [`Frame`].
    #[must_use]
    pub fn new(frame: Frame) -> Self {
        Self { frame }
    }
}

impl RenderOnce for BloodSurfaceView {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let w = px(self.frame.width.max(1.0));
        let h = px(self.frame.height.max(1.0));
        let frame = self.frame;
        canvas(
            move |b, _, _| b,
            move |b, _, window, cx| {
                let origin = b.origin;
                for q in &frame.quads {
                    paint_quad(origin, q, window);
                }
                for tri in &frame.tris {
                    paint_tri(origin, tri, window);
                }
                for st in &frame.strokes {
                    paint_stroke(origin, &frame, st, window);
                }
                for run in &frame.runs {
                    paint_text_run(origin, &frame, run, window, cx);
                }
            },
        )
        .w(w)
        .h(h)
    }
}
