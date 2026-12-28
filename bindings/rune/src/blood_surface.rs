//! Phase 1 Blood-canonical POD display-list painter for Rune.
//!
//! Translates a [`poraui_surface_rs::Frame`] emitted by Blood's canonical
//! `poraui.surface_ffi` (`Quad`, `Stroke`, `TextRun`, `A11yNode`, UTF-8 text &
//! names) directly into a native [`rune::El`] scene tree — zero duplicated
//! component layout, styling, or theme math.

pub use poraui_surface_rs as surface;

use std::f32::consts::{FRAC_PI_2, PI};

use poraui_surface_rs::{Frame, Quad, TextRun, unpremul_linear};
use rune::{Align, Color, El, Shape, TextStyle, canvas, el, text};

fn linear_color(rgba: [f32; 4]) -> Color {
    Color {
        r: rgba[0],
        g: rgba[1],
        b: rgba[2],
        a: rgba[3],
    }
}

fn paint_quad(index: usize, q: &Quad) -> Option<El> {
    let [x, y, w, h] = q.rect;
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    if let Some((start, end, vertical)) = q.gradient_stops_linear() {
        if start[3] <= 0.001 && end[3] <= 0.001 {
            return None;
        }
        let angle = if vertical { PI } else { FRAC_PI_2 };
        let mut node = el()
            .key(format!("blood-quad-{index}"))
            .size(w, h)
            .absolute(x, y)
            .linear_gradient(
                angle,
                [(0.0, linear_color(start)), (1.0, linear_color(end))],
            )
            .a11y_hidden();
        if q.radii.iter().any(|&r| r > 0.0) {
            node = node.corners(q.radii);
        }
        return Some(node);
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
        .absolute(x, y)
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
    Some(node)
}

fn build_vector_layer(frame: &Frame, key: &str) -> Option<El> {
    let mut shape = Shape::new();
    let mut tri_pts = Vec::with_capacity(frame.tris.len() * 3);
    let mut tri_colors = Vec::with_capacity(frame.tris.len());
    for tri in &frame.tris {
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
        // Convert linear-premultiplied to straight linear for Rune's linear Color.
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
    let style = TextStyle::new(run.size_pt.max(1.0), weight);
    let align = match run.align() {
        1 => Align::Center,
        2 => Align::End,
        _ => Align::Start,
    };
    Some(
        el().key(format!("blood-run-{index}"))
            .size(run.rect[2].max(1.0), run.rect[3].max(1.0))
            .absolute(run.x(), run.y())
            .a11y_hidden()
            .child(text(slice).w_full().font(style).color(color).align(align)),
    )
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

/// Render a Blood-canonical POD [`Frame`] into a native [`rune::El`] subtree.
#[must_use]
pub fn render_frame(frame: &Frame) -> El {
    let mut root = el()
        .key(format!("blood-surface-{}", frame.name))
        .size(frame.width.max(1.0), frame.height.max(1.0))
        .clip_x();

    for (i, q) in frame.quads.iter().enumerate() {
        if let Some(node) = paint_quad(i, q) {
            root = root.child(node);
        }
    }

    if let Some(vectors) = build_vector_layer(frame, "blood-vectors") {
        root = root.child(vectors);
    }

    for (i, run) in frame.runs.iter().enumerate() {
        if let Some(node) = paint_text_run(i, frame, run) {
            root = root.child(node);
        }
    }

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
