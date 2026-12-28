//! Phase 1 Blood-canonical POD display-list painter for Rune.
//!
//! Translates a [`poraui_surface_rs::Frame`] emitted by Blood's canonical
//! `poraui.surface_ffi` (`Quad`, `Stroke`, `TextRun`, `A11yNode`, UTF-8 text &
//! names) directly into a native [`rune::El`] scene tree — zero duplicated
//! component layout, styling, or theme math.

pub use poraui_surface_rs as surface;

use poraui_surface_rs::{Frame, Quad, Stroke, TextRun};
use rune::{Color, El, TextStyle, el, text};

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

fn paint_stroke(index: usize, st: &Stroke) -> Option<El> {
    let ink = st.ink_linear();
    if ink[3] <= 0.001 {
        return None;
    }
    let color = linear_color(ink);
    let thickness = st.width();
    let half = thickness * 0.5;
    let dx = st.p1[0] - st.p0[0];
    let dy = st.p1[1] - st.p0[1];

    // Fast path for axis-aligned straight lines (dividers, gridlines, axes).
    if st.kind == 0 && (dx.abs() < 0.5 || dy.abs() < 0.5) {
        let min_x = st.p0[0].min(st.p1[0]);
        let max_x = st.p0[0].max(st.p1[0]);
        let min_y = st.p0[1].min(st.p1[1]);
        let max_y = st.p0[1].max(st.p1[1]);
        let (x, y, w, h) = if dy.abs() < 0.5 {
            (
                min_x,
                min_y - half,
                (max_x - min_x).max(thickness),
                thickness,
            )
        } else {
            (
                min_x - half,
                min_y,
                thickness,
                (max_y - min_y).max(thickness),
            )
        };
        return Some(
            el().key(format!("blood-stroke-{index}"))
                .size(w, h)
                .absolute(x, y)
                .fill(color)
                .radius(half)
                .a11y_hidden(),
        );
    }

    // Sample diagonal lines and quadratic/arc curves along the stroke path so
    // chevrons and icons render as crisp strokes rather than filled AABBs.
    let chord = dx.hypot(dy);
    let steps = ((chord / (thickness * 0.6).max(0.75)).ceil() as usize).clamp(3, 32);
    let mut group = el()
        .key(format!("blood-stroke-{index}"))
        .size(0.0, 0.0)
        .absolute(0.0, 0.0)
        .a11y_hidden();
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let (px, py) = if st.kind == 0 {
            (st.p0[0] + dx * t, st.p0[1] + dy * t)
        } else {
            let u = 1.0 - t;
            (
                u * u * st.p0[0] + 2.0 * u * t * st.ctrl[0] + t * t * st.p1[0],
                u * u * st.p0[1] + 2.0 * u * t * st.ctrl[1] + t * t * st.p1[1],
            )
        };
        group = group.child(
            el().key(format!("blood-stroke-{index}-{s}"))
                .size(thickness, thickness)
                .absolute(px - half, py - half)
                .fill(color)
                .radius(half)
                .a11y_hidden(),
        );
    }
    Some(group)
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
    Some(
        el().key(format!("blood-run-{index}"))
            .size(run.rect[2].max(1.0), run.rect[3].max(1.0))
            .absolute(run.x(), run.y())
            .a11y_hidden()
            .child(text(slice).font(style).color(color)),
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

    for (i, st) in frame.strokes.iter().enumerate() {
        if let Some(node) = paint_stroke(i, st) {
            root = root.child(node);
        }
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
        let label = frame.a11y_label(a11y);
        let mut target = el()
            .key(format!("blood-a11y-{i}"))
            .size(w, h)
            .absolute(x, y)
            .role(a11y_role_name(a11y.role));
        if !label.is_empty() {
            target = target.label(label);
        }
        root = root.child(target);
    }

    root
}
