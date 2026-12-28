//! Engine-agnostic Blood-canonical POD display-list surface bridge for Pora.UI.
//!
//! Blood's `poraui.surface_ffi` renders Pora.UI's canonical components (`Button`, `Select`,
//! `BarChart`, and composite layouts) into flat scalar POD planes (`Quad`, `Tri`, `Stroke`,
//! `TextRun`, `ClipRect`, `A11yNode`, UTF-8 text & names). Both Rune and GPUI paint these
//! exact frames directly onto their native GPU pipelines without duplicating component
//! layout, styling, or state.
//!
//! Two execution modes share one typed Rust API:
//! - **Live Blood FFI (`--features blood-ffi` + `PORAUI_BLOOD_SURFACE_LIB_DIR`)**: drives
//!   Blood's compiled `poraui_surface_ffi` in-process (`BloodSurface::try_open` / `open`,
//!   `step`, `click`, `read_frame`). When `--all-features` or `docs.rs` builds without
//!   `PORAUI_BLOOD_SURFACE_LIB_DIR`, `ffi::IS_LINKED` is `false` and `try_open` returns `None`.
//! - **Zero-toolchain default mode**: loads canonical Blood-exported POD frame fixtures
//!   (`vectors/blood_surface_frames.json`) so Rune and GPUI painters can be compiled and tested
//!   on hosts without the Blood compiler installed.

#![forbid(missing_docs)]

use serde::{Deserialize, Serialize};

/// Canonical C-ABI version shared with `bindings/blood/packages/surface_ffi/surface.blood`.
pub const ABI_VERSION: u32 = 1;

/// Scalar `f32` stride per exported [`Quad`].
pub const QUAD_STRIDE_F32: usize = 23;
/// Scalar `u32` stride per exported [`Quad`] (`flags`).
pub const QUAD_STRIDE_U32: usize = 1;
/// Scalar `f32` stride per exported [`Tri`].
pub const TRI_STRIDE_F32: usize = 18;
/// Scalar `f32` stride per exported [`Stroke`].
pub const STROKE_STRIDE_F32: usize = 11;
/// Scalar `u32` stride per exported [`Stroke`] (`[kind, clip_ix]`).
pub const STROKE_STRIDE_U32: usize = 2;
/// Scalar `f32` stride per exported [`TextRun`].
pub const RUN_STRIDE_F32: usize = 11;
/// Scalar `u32` stride per exported [`TextRun`].
pub const RUN_STRIDE_U32: usize = 4;
/// Scalar `f32` stride per exported [`ClipRect`] (`rect[4] + radii[4]`).
pub const CLIP_STRIDE_F32: usize = 8;
/// Scalar `f32` stride per exported [`A11yNode`].
pub const A11Y_STRIDE_F32: usize = 4;
/// Scalar `u32` stride per exported [`A11yNode`].
pub const A11Y_STRIDE_U32: usize = 6;

/// Sentinel clip index meaning "unclipped" (`ui.engine.NO_CLIP`).
pub const NO_CLIP: u32 = u32::MAX;
/// `Quad::flags` bit elevating a quad onto Blood's overlay layer (`ui.engine.QUAD_OVERLAY`).
pub const QUAD_OVERLAY: u32 = 1 << 2;
/// `Quad::flags` bit marking a 2-stop linear gradient quad (`ui.engine.QUAD_GRADIENT`).
pub const QUAD_GRADIENT: u32 = 1 << 5;
/// `TextRun::face_align` bit elevating a text run onto Blood's overlay layer (`ui.engine.TextRun.align` bit 7).
pub const RUN_OVERLAY: u32 = 1 << 7;

/// `A11yNode::flags` bit for checked / pressed controls (`ui.CHECKED`).
pub const A11Y_FLAG_CHECKED: u32 = 1;
/// `A11yNode::flags` bit for expanded controls (`ui.EXPANDED`).
pub const A11Y_FLAG_EXPANDED: u32 = 2;
/// `A11yNode::flags` bit for selected options/tabs/rows (`ui.SELECTED`).
pub const A11Y_FLAG_SELECTED: u32 = 4;
/// `A11yNode::flags` bit for disabled controls (`ui.DISABLED`).
pub const A11Y_FLAG_DISABLED: u32 = 8;
/// `A11yNode::flags` bit for selectable items (`ui.SELECTABLE`).
pub const A11Y_FLAG_SELECTABLE: u32 = 16;
/// `A11yNode::flags` bit for read-only fields (`ui.READ_ONLY`).
pub const A11Y_FLAG_READ_ONLY: u32 = 32;

/// Canonical Blood component scenes exported by `poraui.surface_ffi`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Scene {
    /// Primary, Secondary, and Danger `poraui.button` row with interactive click counter.
    Button = 0,
    /// `poraui.select` picker over canonical Pora.UI engine options.
    Select = 1,
    /// `poraui.bar_chart` displaying quarterly Orders & Returns series.
    BarChart = 2,
    /// Composite page combining `poraui.button` actions and `poraui.bar_chart`.
    Composite = 3,
}

impl Scene {
    /// Convert a numeric Blood scene ID into a [`Scene`].
    #[must_use]
    pub const fn from_id(id: u32) -> Option<Self> {
        match id {
            0 => Some(Self::Button),
            1 => Some(Self::Select),
            2 => Some(Self::BarChart),
            3 => Some(Self::Composite),
            _ => None,
        }
    }
}

/// Host event kind wire codes matching Blood's `ui.engine.EV_*`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum HostEventKind {
    /// No-op initial render step (`0`).
    None = 0,
    /// Frame clock tick (`EV_TICK = 1`).
    Tick = 1,
    /// Viewport resize (`EV_RESIZE = 2`, width/height in 1/16 pt fixed point).
    Resize = 2,
    /// Pointer move (`EV_MOVE = 3`, coordinates in 1/16 pt fixed point).
    Move = 3,
    /// Primary pointer press (`EV_DOWN = 4`, coordinates in 1/16 pt fixed point).
    Down = 4,
    /// Primary pointer release (`EV_UP = 5`, coordinates in 1/16 pt fixed point).
    Up = 5,
    /// Wheel scroll (`EV_SCROLL = 6`, delta in 1/16 pt fixed point).
    Scroll = 6,
    /// Key press (`EV_KEY = 7`).
    Key = 7,
}

/// Convert a linear-premultiplied RGBA quad color from Blood into straight linear RGBA `[0.0, 1.0]`.
#[must_use]
pub fn unpremul_linear(premul: [f32; 4]) -> [f32; 4] {
    let a = premul[3].clamp(0.0, 1.0);
    if a <= 1e-6 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    [
        (premul[0] / a).clamp(0.0, 1.0),
        (premul[1] / a).clamp(0.0, 1.0),
        (premul[2] / a).clamp(0.0, 1.0),
        a,
    ]
}

/// Convert a single linear sRGB channel `[0.0, 1.0]` into gamma-encoded sRGB `[0.0, 1.0]`.
#[must_use]
pub fn linear_to_srgb(linear: f32) -> f32 {
    let c = linear.clamp(0.0, 1.0);
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        (1.055 * c.powf(1.0 / 2.4) - 0.055).clamp(0.0, 1.0)
    }
}

/// Convert a linear-premultiplied RGBA color from Blood into straight gamma-encoded sRGB `[0.0, 1.0]`.
#[must_use]
pub fn premul_linear_to_srgb(premul: [f32; 4]) -> [f32; 4] {
    let [r, g, b, a] = unpremul_linear(premul);
    [linear_to_srgb(r), linear_to_srgb(g), linear_to_srgb(b), a]
}

/// Unpack a `0xRRGGBBAA` sRGB color into straight gamma-encoded sRGB floats `[0.0, 1.0]`.
#[must_use]
pub fn unpack_srgb_f32(packed: u32) -> [f32; 4] {
    [
        ((packed >> 24) & 0xff) as f32 / 255.0,
        ((packed >> 16) & 0xff) as f32 / 255.0,
        ((packed >> 8) & 0xff) as f32 / 255.0,
        (packed & 0xff) as f32 / 255.0,
    ]
}

/// Convert a single sRGB channel `[0.0, 1.0]` into linear sRGB `[0.0, 1.0]`.
#[must_use]
pub fn srgb_to_linear(srgb: f32) -> f32 {
    let c = srgb.clamp(0.0, 1.0);
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Unpack a `0xRRGGBBAA` sRGB color into straight linear RGBA floats `[0.0, 1.0]`.
#[must_use]
pub fn unpack_linear_f32(packed: u32) -> [f32; 4] {
    let [r, g, b, a] = unpack_srgb_f32(packed);
    [srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b), a]
}

/// One rounded rectangle primitive emitted by Blood's layout and paint engine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Quad {
    /// `[x, y, w, h]` in logical points.
    pub rect: [f32; 4],
    /// `[x, y, w, h]` clip rect (`[0; 4]` = unclipped).
    pub clip: [f32; 4],
    /// Corner radii `[tl, tr, br, bl]` in logical points.
    pub radii: [f32; 4],
    /// Border stroke width in logical points.
    pub border_w: f32,
    /// Fill color in linear-premultiplied RGBA.
    pub fill: [f32; 4],
    /// Border color in linear-premultiplied RGBA.
    pub border_color: [f32; 4],
    /// Optional shadow blur sigma in logical points.
    pub shadow_blur: f32,
    /// Optional shadow vertical offset in logical points.
    pub shadow_dy: f32,
    /// Lossless Blood `QUAD_*` flags (squircle, overlay, clip index).
    pub flags: u32,
}

impl Quad {
    /// Fill color as straight linear RGBA (for Rune's linear `rune::Color`).
    #[must_use]
    pub fn fill_linear(&self) -> [f32; 4] {
        unpremul_linear(self.fill)
    }

    /// Fill color as straight sRGB RGBA (for GPUI's `gpui::Rgba`).
    #[must_use]
    pub fn fill_srgb(&self) -> [f32; 4] {
        premul_linear_to_srgb(self.fill)
    }

    /// Border color as straight linear RGBA.
    #[must_use]
    pub fn border_linear(&self) -> [f32; 4] {
        unpremul_linear(self.border_color)
    }

    /// Border color as straight sRGB RGBA.
    #[must_use]
    pub fn border_srgb(&self) -> [f32; 4] {
        premul_linear_to_srgb(self.border_color)
    }

    /// Whether `self.clip` carries a positive clip area.
    #[must_use]
    pub fn has_clip(&self) -> bool {
        self.clip[2] > 0.0 && self.clip[3] > 0.0
    }

    /// Whether Blood placed this quad on the overlay layer (popups, select menus, modals).
    #[must_use]
    pub const fn is_overlay(&self) -> bool {
        (self.flags & QUAD_OVERLAY) != 0
    }

    /// Whether this quad is a 2-stop linear gradient (`fill` -> `border_color`).
    #[must_use]
    pub const fn is_gradient(&self) -> bool {
        (self.flags & QUAD_GRADIENT) != 0
    }

    /// For a [`Self::is_gradient`] quad, `true` means top-to-bottom (vertical) and `false`
    /// means left-to-right (horizontal), matching Blood's `shadow.x > 0.5` convention.
    #[must_use]
    pub fn gradient_vertical(&self) -> bool {
        self.shadow_blur > 0.5
    }

    /// Decode a 2-stop linear gradient as `(start_linear, end_linear, vertical)` for Rune.
    #[must_use]
    pub fn gradient_stops_linear(&self) -> Option<([f32; 4], [f32; 4], bool)> {
        if !self.is_gradient() {
            return None;
        }
        Some((
            self.fill_linear(),
            self.border_linear(),
            self.gradient_vertical(),
        ))
    }

    /// Decode a 2-stop linear gradient as `(start_srgb, end_srgb, vertical)` for GPUI.
    #[must_use]
    pub fn gradient_stops_srgb(&self) -> Option<([f32; 4], [f32; 4], bool)> {
        if !self.is_gradient() {
            return None;
        }
        Some((
            self.fill_srgb(),
            self.border_srgb(),
            self.gradient_vertical(),
        ))
    }
}

/// One Gouraud-shaded triangle emitted by Blood (charts, icons, decorative flowers).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tri {
    /// First vertex `[x, y]` in logical points.
    pub a: [f32; 2],
    /// Second vertex `[x, y]` in logical points.
    pub b: [f32; 2],
    /// Third vertex `[x, y]` in logical points.
    pub c: [f32; 2],
    /// Vertex A linear-premultiplied RGBA.
    pub ink_a: [f32; 4],
    /// Vertex B linear-premultiplied RGBA.
    pub ink_b: [f32; 4],
    /// Vertex C linear-premultiplied RGBA.
    pub ink_c: [f32; 4],
}

/// One stroked line, quadratic Bézier, or arc emitted by Blood (chevrons, chart axes, dividers).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    /// Start point `[x0, y0]`.
    pub p0: [f32; 2],
    /// Control point `[cx, cy]` (midpoint for straight lines).
    pub ctrl: [f32; 2],
    /// End point `[x1, y1]`.
    pub p1: [f32; 2],
    /// Half stroke width in logical points.
    pub half_width: f32,
    /// Linear-premultiplied RGBA ink.
    pub ink: [f32; 4],
    /// `0` = line, `1` = quadratic Bézier, `2` = circular arc.
    pub kind: u32,
    /// 0-based index into [`Frame::clips`] (`NO_CLIP` / `u32::MAX` = unclipped).
    #[serde(default = "no_clip_default")]
    pub clip_ix: u32,
}

const fn no_clip_default() -> u32 {
    NO_CLIP
}

/// Decoded circular arc geometry for Blood's `STROKE_ARC` (`kind == 2`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcSpec {
    /// Circle center `[cx, cy]` in logical points.
    pub center: [f32; 2],
    /// Circle radius in logical points.
    pub radius: f32,
    /// Starting angle in radians (`0` = +X axis, increasing clockwise in screen space).
    pub start_rad: f32,
    /// Ending angle in radians (sweeping monotonically from `start_rad` to `end_rad`).
    pub end_rad: f32,
}

impl Stroke {
    /// Full stroke width in logical points.
    #[must_use]
    pub fn width(&self) -> f32 {
        (self.half_width * 2.0).max(1.0)
    }

    /// Stroke ink as straight linear RGBA.
    #[must_use]
    pub fn ink_linear(&self) -> [f32; 4] {
        unpremul_linear(self.ink)
    }

    /// Stroke ink as straight sRGB RGBA.
    #[must_use]
    pub fn ink_srgb(&self) -> [f32; 4] {
        premul_linear_to_srgb(self.ink)
    }

    /// Decode Blood's `STROKE_ARC` (`kind == 2`) encoding (`p0 = center`, `ctrl = [a0, a1]`,
    /// `p1 = [radius, 0]`).
    #[must_use]
    pub fn arc(&self) -> Option<ArcSpec> {
        if self.kind != 2 {
            return None;
        }
        let radius = self.p1[0];
        if !radius.is_finite() || radius <= 0.0 {
            return None;
        }
        let start_rad = self.ctrl[0];
        let end_rad = self.ctrl[1];
        if !start_rad.is_finite() || !end_rad.is_finite() {
            return None;
        }
        Some(ArcSpec {
            center: self.p0,
            radius,
            start_rad,
            end_rad,
        })
    }

    /// Sample this stroke (straight line, quadratic Bézier, or circular arc) into a polyline
    /// suitable for direct GPU vector stroke submission in Rune or GPUI.
    #[must_use]
    pub fn sample_polyline(&self, max_step_px: f32) -> Vec<[f32; 2]> {
        let step_px = max_step_px.max(0.5);
        if let Some(arc) = self.arc() {
            let sweep = arc.end_rad - arc.start_rad;
            let arc_len = (arc.radius * sweep.abs()).max(1.0);
            let steps = ((arc_len / step_px).ceil() as usize).clamp(8, 96);
            let mut pts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let a = arc.start_rad + sweep * t;
                pts.push([
                    arc.center[0] + arc.radius * a.cos(),
                    arc.center[1] + arc.radius * a.sin(),
                ]);
            }
            return pts;
        }
        if self.kind == 1 {
            let l0 = (self.ctrl[0] - self.p0[0]).hypot(self.ctrl[1] - self.p0[1]);
            let l1 = (self.p1[0] - self.ctrl[0]).hypot(self.p1[1] - self.ctrl[1]);
            let approx_len = (l0 + l1).max(1.0);
            let steps = ((approx_len / step_px).ceil() as usize).clamp(4, 48);
            let mut pts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let u = 1.0 - t;
                pts.push([
                    u * u * self.p0[0] + 2.0 * u * t * self.ctrl[0] + t * t * self.p1[0],
                    u * u * self.p0[1] + 2.0 * u * t * self.ctrl[1] + t * t * self.p1[1],
                ]);
            }
            return pts;
        }
        vec![self.p0, self.p1]
    }
}

/// One rounded clip rectangle emitted by Blood's clip stack (`fb.clips`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClipRect {
    /// `[x, y, w, h]` in logical points.
    pub rect: [f32; 4],
    /// Corner radii `[tl, tr, br, bl]` in logical points.
    pub radii: [f32; 4],
}

/// One shaped text run referencing a slice of [`Frame::text`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextRun {
    /// Resting bounding box `[x, y, w, h]` in logical points.
    pub rect: [f32; 4],
    /// Clip rectangle `[x, y, w, h]` (`[0; 4]` = unclipped).
    pub clip: [f32; 4],
    /// Animated translation offset `[dx, dy]` in logical points.
    pub shift: [f32; 2],
    /// Font size in logical points.
    pub size_pt: f32,
    /// UTF-8 byte offset inside [`Frame::text`].
    pub byte_off: u32,
    /// UTF-8 byte length inside [`Frame::text`].
    pub byte_len: u32,
    /// Packed `0xRRGGBBAA` sRGB color.
    pub rgba: u32,
    /// Packed `(face << 8) | align_flags`.
    pub face_align: u32,
}

impl TextRun {
    /// Effective top-left X coordinate including animated shift.
    #[must_use]
    pub fn x(&self) -> f32 {
        self.rect[0] + self.shift[0]
    }

    /// Effective top-left Y coordinate including animated shift.
    #[must_use]
    pub fn y(&self) -> f32 {
        self.rect[1] + self.shift[1]
    }

    /// Blood font face slot (`0=Regular`, `1=Medium`, `2=Semibold`, `3=Bold`, `4=Mono`).
    #[must_use]
    pub fn face(&self) -> u8 {
        ((self.face_align >> 8) & 0xff) as u8
    }

    /// Horizontal text alignment (`0=Left`, `1=Center`, `2=Right`).
    #[must_use]
    pub fn align(&self) -> u8 {
        (self.face_align & 0x3) as u8
    }

    /// Whether Blood placed this text run on the overlay layer (`ui.engine.TextRun.align` bit 7).
    #[must_use]
    pub const fn is_overlay(&self) -> bool {
        (self.face_align & RUN_OVERLAY) != 0
    }

    /// Whether `self.clip` carries a positive clip area.
    #[must_use]
    pub fn has_clip(&self) -> bool {
        self.clip[2] > 0.0 && self.clip[3] > 0.0
    }

    /// Text color as straight linear RGBA (for Rune).
    #[must_use]
    pub fn color_linear(&self) -> [f32; 4] {
        unpack_linear_f32(self.rgba)
    }

    /// Text color as straight sRGB RGBA (for GPUI).
    #[must_use]
    pub fn color_srgb(&self) -> [f32; 4] {
        unpack_srgb_f32(self.rgba)
    }
}

/// One semantic accessibility / hit-target node emitted by Blood.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct A11yNode {
    /// Bounds `[x, y, w, h]` in logical points.
    pub rect: [f32; 4],
    /// Label UTF-8 byte offset inside [`Frame::names`].
    pub label_at: u32,
    /// Label UTF-8 byte length.
    pub label_len: u32,
    /// Value UTF-8 byte offset inside [`Frame::names`].
    pub value_at: u32,
    /// Value UTF-8 byte length.
    pub value_len: u32,
    /// Blood accessibility role tag (`ui.engine.A11yRole`).
    pub role: u32,
    /// Blood accessibility state flags.
    pub flags: u32,
}

impl A11yNode {
    /// Whether this node has the `CHECKED` / pressed bit set (`ui.CHECKED`).
    #[must_use]
    pub const fn is_checked(&self) -> bool {
        (self.flags & A11Y_FLAG_CHECKED) != 0
    }

    /// Whether this node has the `EXPANDED` bit set (`ui.EXPANDED`).
    #[must_use]
    pub const fn is_expanded(&self) -> bool {
        (self.flags & A11Y_FLAG_EXPANDED) != 0
    }

    /// Whether this node has the `SELECTED` bit set (`ui.SELECTED`).
    #[must_use]
    pub const fn is_selected(&self) -> bool {
        (self.flags & A11Y_FLAG_SELECTED) != 0
    }

    /// Whether this node has the `DISABLED` bit set (`ui.DISABLED`).
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        (self.flags & A11Y_FLAG_DISABLED) != 0
    }

    /// Whether this node has the `SELECTABLE` bit set (`ui.SELECTABLE`).
    #[must_use]
    pub const fn is_selectable(&self) -> bool {
        (self.flags & A11Y_FLAG_SELECTABLE) != 0
    }

    /// Whether this node has the `READ_ONLY` bit set (`ui.READ_ONLY`).
    #[must_use]
    pub const fn is_read_only(&self) -> bool {
        (self.flags & A11Y_FLAG_READ_ONLY) != 0
    }
}

/// Complete engine-agnostic display-list frame emitted by Blood's canonical UI runtime.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    /// Human-readable scene tag.
    pub name: String,
    /// Numeric [`Scene`] ID.
    pub scene_id: u32,
    /// Logical viewport width in points.
    pub width: f32,
    /// Logical viewport height in points.
    pub height: f32,
    /// Whether dark appearance was active.
    pub dark: bool,
    /// Active Blood theme preset ID.
    pub preset_id: u32,
    /// Interactive click counter from Blood's model.
    pub clicks: u32,
    /// Currently selected picker index (`u32::MAX` if none).
    pub selected_index: u32,
    /// Rounded rectangle primitives.
    pub quads: Vec<Quad>,
    /// Gouraud triangle primitives.
    pub tris: Vec<Tri>,
    /// Vector stroke primitives (lines, Béziers, arcs).
    pub strokes: Vec<Stroke>,
    /// Clip stack rectangles referenced by 1-based clip indices.
    #[serde(default)]
    pub clips: Vec<ClipRect>,
    /// Shaped text runs referencing [`Self::text`].
    pub runs: Vec<TextRun>,
    /// Accessibility / interactive target nodes referencing [`Self::names`].
    pub a11y: Vec<A11yNode>,
    /// UTF-8 text byte plane referenced by [`TextRun`].
    pub text: String,
    /// UTF-8 accessibility names byte plane referenced by [`A11yNode`].
    pub names: String,
}

impl Frame {
    /// Resolve the UTF-8 substring referenced by a [`TextRun`].
    #[must_use]
    pub fn text_of(&self, run: &TextRun) -> &str {
        let start = run.byte_off as usize;
        let end = start.saturating_add(run.byte_len as usize);
        self.text.get(start..end).unwrap_or("")
    }

    /// Resolve the UTF-8 label referenced by an [`A11yNode`].
    #[must_use]
    pub fn a11y_label(&self, node: &A11yNode) -> &str {
        let start = node.label_at as usize;
        let end = start.saturating_add(node.label_len as usize);
        self.names.get(start..end).unwrap_or("")
    }

    /// Resolve the UTF-8 value referenced by an [`A11yNode`].
    #[must_use]
    pub fn a11y_value(&self, node: &A11yNode) -> &str {
        let start = node.value_at as usize;
        let end = start.saturating_add(node.value_len as usize);
        self.names.get(start..end).unwrap_or("")
    }

    /// Resolve the best non-empty accessible name for an [`A11yNode`] (prefers label, falls
    /// back to value for controls such as tabs and calendar cells that carry their name in value).
    #[must_use]
    pub fn a11y_accessible_name(&self, node: &A11yNode) -> &str {
        let label = self.a11y_label(node);
        if !label.is_empty() {
            label
        } else {
            self.a11y_value(node)
        }
    }

    /// Resolve a 0-based clip index (`NO_CLIP` / `u32::MAX` = unclipped) into a [`ClipRect`].
    #[must_use]
    pub fn clip_rect(&self, clip_ix: u32) -> Option<&ClipRect> {
        if clip_ix == NO_CLIP {
            return None;
        }
        self.clips.get(clip_ix as usize)
    }

    /// Load a canonical Blood-exported POD frame fixture (zero-toolchain mode).
    #[must_use]
    pub fn canonical_fixture(scene: Scene) -> Self {
        #[derive(Deserialize)]
        struct FixtureBundle {
            abi_version: u32,
            scenes: Vec<Frame>,
        }
        let bundle: FixtureBundle =
            serde_json::from_str(include_str!("../vectors/blood_surface_frames.json"))
                .expect("valid Blood canonical surface fixtures");
        assert_eq!(bundle.abi_version, ABI_VERSION);
        bundle
            .scenes
            .into_iter()
            .find(|s| s.scene_id == scene as u32)
            .expect("fixture for requested Scene")
    }
}

/// Live C-ABI bindings to Blood's compiled `poraui_surface_ffi` library.
#[cfg(feature = "blood-ffi")]
#[allow(unsafe_code)]
pub mod ffi {
    use std::marker::PhantomData;

    use super::{Frame, HostEventKind, Scene};

    /// Whether `poraui_surface_ffi` was linked at build time via `PORAUI_BLOOD_SURFACE_LIB_DIR`.
    pub const IS_LINKED: bool = cfg!(poraui_blood_surface_linked);

    #[cfg(poraui_blood_surface_linked)]
    mod native {
        use std::cell::Cell;
        use std::ffi::{CStr, c_char};

        use super::super::{
            A11Y_STRIDE_F32, A11Y_STRIDE_U32, A11yNode, CLIP_STRIDE_F32, ClipRect, Frame,
            HostEventKind, QUAD_STRIDE_F32, QUAD_STRIDE_U32, Quad, RUN_STRIDE_F32, RUN_STRIDE_U32,
            STROKE_STRIDE_F32, STROKE_STRIDE_U32, Scene, Stroke, TRI_STRIDE_F32, TextRun, Tri,
        };

        thread_local! {
            static BLOOD_SURFACE_THREAD_DEPTH: Cell<usize> = const { Cell::new(0) };
        }

        fn clamp_dim(v: f32, fallback: f32) -> f32 {
            if v.is_finite() && v > 1.0 && v <= 16_384.0 {
                v
            } else {
                fallback
            }
        }

        unsafe extern "C" {
            fn blood_thread_enter() -> i32;
            fn blood_thread_leave();
            fn blood_last_trap_code() -> i32;
            fn blood_last_trap_msg() -> *const c_char;
            fn poraui_surface_abi_version() -> u32;
            fn poraui_surface_open(
                width: f32,
                height: f32,
                scene_id: u32,
                dark: u32,
                preset_id: u32,
            ) -> u64;
            fn poraui_surface_close(handle: u64) -> bool;
            fn poraui_surface_configure(
                handle: u64,
                width: f32,
                height: f32,
                scene_id: u32,
                dark: u32,
                preset_id: u32,
            ) -> bool;
            fn poraui_surface_step(
                handle: u64,
                now_ns: u64,
                kind: u32,
                mods: u32,
                a: i32,
                b: i32,
                counts_ptr: *mut u32,
                counts_len: usize,
            ) -> u32;
            fn poraui_surface_read_quads(
                handle: u64,
                out_f32_ptr: *mut f32,
                out_f32_len: usize,
                out_u32_ptr: *mut u32,
                out_u32_len: usize,
            ) -> u32;
            fn poraui_surface_read_tris(handle: u64, out_ptr: *mut f32, out_len: usize) -> u32;
            fn poraui_surface_read_strokes(
                handle: u64,
                out_f32_ptr: *mut f32,
                out_f32_len: usize,
                out_u32_ptr: *mut u32,
                out_u32_len: usize,
            ) -> u32;
            fn poraui_surface_read_clips(handle: u64, out_ptr: *mut f32, out_len: usize) -> u32;
            fn poraui_surface_read_runs(
                handle: u64,
                out_f32_ptr: *mut f32,
                out_f32_len: usize,
                out_u32_ptr: *mut u32,
                out_u32_len: usize,
            ) -> u32;
            fn poraui_surface_read_text(handle: u64, out_ptr: *mut u8, out_len: usize) -> u32;
            fn poraui_surface_read_names(handle: u64, out_ptr: *mut u8, out_len: usize) -> u32;
            fn poraui_surface_read_a11y(
                handle: u64,
                out_f32_ptr: *mut f32,
                out_f32_len: usize,
                out_u32_ptr: *mut u32,
                out_u32_len: usize,
            ) -> u32;
        }

        fn assert_no_trap(op: &str) {
            let code = unsafe { blood_last_trap_code() };
            if code != 0 {
                let ptr = unsafe { blood_last_trap_msg() };
                let msg = if ptr.is_null() {
                    "<no message>"
                } else {
                    unsafe { CStr::from_ptr(ptr) }
                        .to_str()
                        .unwrap_or("<non-utf8 trap message>")
                };
                panic!("Blood surface FFI trap during {op} (code {code}): {msg}");
            }
        }

        pub(super) fn thread_enter() {
            BLOOD_SURFACE_THREAD_DEPTH.with(|depth| {
                let current = depth.get();
                if current == 0 {
                    let rc = unsafe { blood_thread_enter() };
                    assert_eq!(rc, 0, "blood_thread_enter failed with {rc}");
                }
                depth.set(current.checked_add(1).expect("thread depth overflow"));
            });
        }

        pub(super) fn thread_leave() {
            let _ = BLOOD_SURFACE_THREAD_DEPTH.try_with(|depth| {
                let next = depth.get().checked_sub(1).expect("thread depth underflow");
                depth.set(next);
                if next == 0 {
                    unsafe { blood_thread_leave() };
                }
            });
        }

        pub(super) fn abi_version() -> u32 {
            let v = unsafe { poraui_surface_abi_version() };
            assert_no_trap("poraui_surface_abi_version");
            v
        }

        pub(super) struct InnerSurface {
            handle: u64,
            scene: Scene,
            width: f32,
            height: f32,
            dark: bool,
            preset_id: u32,
            last_counts: [u32; 11],
        }

        impl InnerSurface {
            pub(super) fn open(
                width: f32,
                height: f32,
                scene: Scene,
                dark: bool,
                preset_id: u32,
            ) -> Self {
                let got_abi = abi_version();
                assert_eq!(
                    got_abi,
                    super::super::ABI_VERSION,
                    "poraui_surface_ffi ABI mismatch (library={got_abi}, rust={})",
                    super::super::ABI_VERSION
                );
                let w = clamp_dim(width, 400.0);
                let h = clamp_dim(height, 300.0);
                let handle =
                    unsafe { poraui_surface_open(w, h, scene as u32, u32::from(dark), preset_id) };
                assert_no_trap("poraui_surface_open");
                assert_ne!(handle, 0, "poraui_surface_open returned null handle");
                Self {
                    handle,
                    scene,
                    width: w,
                    height: h,
                    dark,
                    preset_id,
                    last_counts: [0; 11],
                }
            }

            pub(super) fn configure(
                &mut self,
                width: f32,
                height: f32,
                scene: Scene,
                dark: bool,
                preset_id: u32,
            ) {
                let w = clamp_dim(width, 400.0);
                let h = clamp_dim(height, 300.0);
                let ok = unsafe {
                    poraui_surface_configure(
                        self.handle,
                        w,
                        h,
                        scene as u32,
                        u32::from(dark),
                        preset_id,
                    )
                };
                assert_no_trap("poraui_surface_configure");
                assert!(ok, "poraui_surface_configure rejected handle");
                self.width = w;
                self.height = h;
                self.scene = scene;
                self.dark = dark;
                self.preset_id = preset_id;
                self.last_counts = [0; 11];
            }

            pub(super) fn step(
                &mut self,
                now_ns: u64,
                kind: HostEventKind,
                mods: u32,
                a: i32,
                b: i32,
            ) {
                let ok = unsafe {
                    poraui_surface_step(
                        self.handle,
                        now_ns,
                        kind as u32,
                        mods,
                        a,
                        b,
                        self.last_counts.as_mut_ptr(),
                        self.last_counts.len(),
                    )
                };
                assert_no_trap("poraui_surface_step");
                assert_eq!(ok, 1, "poraui_surface_step failed");
            }

            pub(super) fn click(&mut self, now_ns: u64, x: f32, y: f32) {
                assert!(
                    x.is_finite() && y.is_finite(),
                    "click coordinates must be finite, got ({x}, {y})"
                );
                let fx = (x * 16.0).round().clamp(i32::MIN as f32, i32::MAX as f32) as i32;
                let fy = (y * 16.0).round().clamp(i32::MIN as f32, i32::MAX as f32) as i32;
                self.step(now_ns, HostEventKind::Move, 0, fx, fy);
                self.step(
                    now_ns.saturating_add(1_000_000),
                    HostEventKind::Down,
                    0,
                    fx,
                    fy,
                );
                self.step(
                    now_ns.saturating_add(2_000_000),
                    HostEventKind::Up,
                    0,
                    fx,
                    fy,
                );
            }

            pub(super) fn read_frame(&self) -> Frame {
                let nq = self.last_counts[0] as usize;
                let nt = self.last_counts[1] as usize;
                let ns = self.last_counts[2] as usize;
                let nr = self.last_counts[3] as usize;
                let nc = self.last_counts[4] as usize;
                let na = self.last_counts[5] as usize;
                let ntb = self.last_counts[6] as usize;
                let nnb = self.last_counts[10] as usize;

                let mut quads = Vec::with_capacity(nq);
                if nq > 0 {
                    let f_len = nq
                        .checked_mul(QUAD_STRIDE_F32)
                        .expect("quad f32 buffer overflow");
                    let u_len = nq
                        .checked_mul(QUAD_STRIDE_U32)
                        .expect("quad u32 buffer overflow");
                    let mut fbuf = vec![0.0f32; f_len];
                    let mut ubuf = vec![0u32; u_len];
                    let got = (unsafe {
                        poraui_surface_read_quads(
                            self.handle,
                            fbuf.as_mut_ptr(),
                            fbuf.len(),
                            ubuf.as_mut_ptr(),
                            ubuf.len(),
                        )
                    } as usize)
                        .min(nq);
                    assert_no_trap("poraui_surface_read_quads");
                    for i in 0..got {
                        let o = i * QUAD_STRIDE_F32;
                        quads.push(Quad {
                            rect: [fbuf[o], fbuf[o + 1], fbuf[o + 2], fbuf[o + 3]],
                            clip: [fbuf[o + 4], fbuf[o + 5], fbuf[o + 6], fbuf[o + 7]],
                            radii: [fbuf[o + 8], fbuf[o + 9], fbuf[o + 10], fbuf[o + 11]],
                            border_w: fbuf[o + 12],
                            fill: [fbuf[o + 13], fbuf[o + 14], fbuf[o + 15], fbuf[o + 16]],
                            border_color: [fbuf[o + 17], fbuf[o + 18], fbuf[o + 19], fbuf[o + 20]],
                            shadow_blur: fbuf[o + 21],
                            shadow_dy: fbuf[o + 22],
                            flags: ubuf[i * QUAD_STRIDE_U32],
                        });
                    }
                }

                let mut tris = Vec::with_capacity(nt);
                if nt > 0 {
                    let f_len = nt
                        .checked_mul(TRI_STRIDE_F32)
                        .expect("tri f32 buffer overflow");
                    let mut buf = vec![0.0f32; f_len];
                    let got = (unsafe {
                        poraui_surface_read_tris(self.handle, buf.as_mut_ptr(), buf.len())
                    } as usize)
                        .min(nt);
                    assert_no_trap("poraui_surface_read_tris");
                    for i in 0..got {
                        let o = i * TRI_STRIDE_F32;
                        tris.push(Tri {
                            a: [buf[o], buf[o + 1]],
                            b: [buf[o + 2], buf[o + 3]],
                            c: [buf[o + 4], buf[o + 5]],
                            ink_a: [buf[o + 6], buf[o + 7], buf[o + 8], buf[o + 9]],
                            ink_b: [buf[o + 10], buf[o + 11], buf[o + 12], buf[o + 13]],
                            ink_c: [buf[o + 14], buf[o + 15], buf[o + 16], buf[o + 17]],
                        });
                    }
                }

                let mut strokes = Vec::with_capacity(ns);
                if ns > 0 {
                    let f_len = ns
                        .checked_mul(STROKE_STRIDE_F32)
                        .expect("stroke f32 buffer overflow");
                    let u_len = ns
                        .checked_mul(STROKE_STRIDE_U32)
                        .expect("stroke u32 buffer overflow");
                    let mut fbuf = vec![0.0f32; f_len];
                    let mut ubuf = vec![0u32; u_len];
                    let got = (unsafe {
                        poraui_surface_read_strokes(
                            self.handle,
                            fbuf.as_mut_ptr(),
                            fbuf.len(),
                            ubuf.as_mut_ptr(),
                            ubuf.len(),
                        )
                    } as usize)
                        .min(ns);
                    assert_no_trap("poraui_surface_read_strokes");
                    for i in 0..got {
                        let o = i * STROKE_STRIDE_F32;
                        let uo = i * STROKE_STRIDE_U32;
                        strokes.push(Stroke {
                            p0: [fbuf[o], fbuf[o + 1]],
                            ctrl: [fbuf[o + 2], fbuf[o + 3]],
                            p1: [fbuf[o + 4], fbuf[o + 5]],
                            half_width: fbuf[o + 6],
                            ink: [fbuf[o + 7], fbuf[o + 8], fbuf[o + 9], fbuf[o + 10]],
                            kind: ubuf[uo],
                            clip_ix: ubuf[uo + 1],
                        });
                    }
                }

                let mut clips = Vec::with_capacity(nc);
                if nc > 0 {
                    let f_len = nc
                        .checked_mul(CLIP_STRIDE_F32)
                        .expect("clip f32 buffer overflow");
                    let mut buf = vec![0.0f32; f_len];
                    let got = (unsafe {
                        poraui_surface_read_clips(self.handle, buf.as_mut_ptr(), buf.len())
                    } as usize)
                        .min(nc);
                    assert_no_trap("poraui_surface_read_clips");
                    for i in 0..got {
                        let o = i * CLIP_STRIDE_F32;
                        clips.push(ClipRect {
                            rect: [buf[o], buf[o + 1], buf[o + 2], buf[o + 3]],
                            radii: [buf[o + 4], buf[o + 5], buf[o + 6], buf[o + 7]],
                        });
                    }
                }

                let mut runs = Vec::with_capacity(nr);
                if nr > 0 {
                    let f_len = nr
                        .checked_mul(RUN_STRIDE_F32)
                        .expect("run f32 buffer overflow");
                    let u_len = nr
                        .checked_mul(RUN_STRIDE_U32)
                        .expect("run u32 buffer overflow");
                    let mut fb = vec![0.0f32; f_len];
                    let mut ub = vec![0u32; u_len];
                    let got = (unsafe {
                        poraui_surface_read_runs(
                            self.handle,
                            fb.as_mut_ptr(),
                            fb.len(),
                            ub.as_mut_ptr(),
                            ub.len(),
                        )
                    } as usize)
                        .min(nr);
                    assert_no_trap("poraui_surface_read_runs");
                    for i in 0..got {
                        let fo = i * RUN_STRIDE_F32;
                        let uo = i * RUN_STRIDE_U32;
                        runs.push(TextRun {
                            rect: [fb[fo], fb[fo + 1], fb[fo + 2], fb[fo + 3]],
                            clip: [fb[fo + 4], fb[fo + 5], fb[fo + 6], fb[fo + 7]],
                            shift: [fb[fo + 8], fb[fo + 9]],
                            size_pt: fb[fo + 10],
                            byte_off: ub[uo],
                            byte_len: ub[uo + 1],
                            rgba: ub[uo + 2],
                            face_align: ub[uo + 3],
                        });
                    }
                }

                let text = if ntb > 0 {
                    let mut tb = vec![0u8; ntb];
                    let got = (unsafe {
                        poraui_surface_read_text(self.handle, tb.as_mut_ptr(), tb.len())
                    } as usize)
                        .min(ntb);
                    assert_no_trap("poraui_surface_read_text");
                    tb.truncate(got);
                    String::from_utf8_lossy(&tb).into_owned()
                } else {
                    String::new()
                };

                let names = if nnb > 0 {
                    let mut nb = vec![0u8; nnb];
                    let got = (unsafe {
                        poraui_surface_read_names(self.handle, nb.as_mut_ptr(), nb.len())
                    } as usize)
                        .min(nnb);
                    assert_no_trap("poraui_surface_read_names");
                    nb.truncate(got);
                    String::from_utf8_lossy(&nb).into_owned()
                } else {
                    String::new()
                };

                let mut a11y = Vec::with_capacity(na);
                if na > 0 {
                    let f_len = na
                        .checked_mul(A11Y_STRIDE_F32)
                        .expect("a11y f32 buffer overflow");
                    let u_len = na
                        .checked_mul(A11Y_STRIDE_U32)
                        .expect("a11y u32 buffer overflow");
                    let mut af = vec![0.0f32; f_len];
                    let mut au = vec![0u32; u_len];
                    let got = (unsafe {
                        poraui_surface_read_a11y(
                            self.handle,
                            af.as_mut_ptr(),
                            af.len(),
                            au.as_mut_ptr(),
                            au.len(),
                        )
                    } as usize)
                        .min(na);
                    assert_no_trap("poraui_surface_read_a11y");
                    for i in 0..got {
                        let fo = i * A11Y_STRIDE_F32;
                        let uo = i * A11Y_STRIDE_U32;
                        a11y.push(A11yNode {
                            rect: [af[fo], af[fo + 1], af[fo + 2], af[fo + 3]],
                            label_at: au[uo],
                            label_len: au[uo + 1],
                            value_at: au[uo + 2],
                            value_len: au[uo + 3],
                            role: au[uo + 4],
                            flags: au[uo + 5],
                        });
                    }
                }

                Frame {
                    name: format!("{:?}", self.scene).to_lowercase(),
                    scene_id: self.scene as u32,
                    width: self.width,
                    height: self.height,
                    dark: self.dark,
                    preset_id: self.preset_id,
                    clicks: self.last_counts[7],
                    selected_index: self.last_counts[8],
                    quads,
                    tris,
                    strokes,
                    clips,
                    runs,
                    a11y,
                    text,
                    names,
                }
            }
        }

        impl Drop for InnerSurface {
            fn drop(&mut self) {
                if self.handle != 0 {
                    let _ = unsafe { poraui_surface_close(self.handle) };
                    self.handle = 0;
                }
            }
        }
    }

    /// Re-entrant, thread-affine (`!Send + !Sync`) Blood runtime registration guard.
    pub struct BloodThreadGuard {
        _not_send_sync: PhantomData<*const ()>,
    }

    impl BloodThreadGuard {
        /// Register the current Rust thread with Blood's runtime, or return `None` when
        /// `poraui_surface_ffi` was not linked via `PORAUI_BLOOD_SURFACE_LIB_DIR`.
        #[must_use]
        pub fn try_enter() -> Option<Self> {
            #[cfg(poraui_blood_surface_linked)]
            {
                native::thread_enter();
                Some(Self {
                    _not_send_sync: PhantomData,
                })
            }
            #[cfg(not(poraui_blood_surface_linked))]
            {
                None
            }
        }

        /// Register the current Rust thread with Blood's runtime.
        ///
        /// # Panics
        /// Panics if `PORAUI_BLOOD_SURFACE_LIB_DIR` was not set at build time.
        #[must_use]
        pub fn enter() -> Self {
            Self::try_enter().expect(
                "poraui_surface_ffi is not linked; set PORAUI_BLOOD_SURFACE_LIB_DIR at build time",
            )
        }

        /// Query Blood's surface ABI version.
        #[must_use]
        pub fn abi_version(&self) -> u32 {
            #[cfg(poraui_blood_surface_linked)]
            {
                native::abi_version()
            }
            #[cfg(not(poraui_blood_surface_linked))]
            {
                super::ABI_VERSION
            }
        }
    }

    impl Drop for BloodThreadGuard {
        fn drop(&mut self) {
            #[cfg(poraui_blood_surface_linked)]
            native::thread_leave();
        }
    }

    /// Live RAII Blood headless UI surface (`!Send + !Sync`).
    ///
    /// Field order is load-bearing: Rust drops struct fields in declaration order, so `inner`
    /// MUST be declared before `_guard` to guarantee `poraui_surface_close` executes while the
    /// thread is still registered with Blood's runtime (`blood_thread_leave` runs last).
    pub struct BloodSurface {
        #[cfg(poraui_blood_surface_linked)]
        inner: native::InnerSurface,
        _guard: BloodThreadGuard,
    }

    impl BloodSurface {
        /// Whether Blood's native `poraui_surface_ffi` library was linked into this build.
        #[must_use]
        pub const fn is_linked() -> bool {
            IS_LINKED
        }

        /// Open a live Blood rendering surface if `poraui_surface_ffi` was linked at build time.
        #[must_use]
        pub fn try_open(
            width: f32,
            height: f32,
            scene: Scene,
            dark: bool,
            preset_id: u32,
        ) -> Option<Self> {
            #[cfg(poraui_blood_surface_linked)]
            {
                let guard = BloodThreadGuard::try_enter()?;
                let inner = native::InnerSurface::open(width, height, scene, dark, preset_id);
                Some(Self {
                    inner,
                    _guard: guard,
                })
            }
            #[cfg(not(poraui_blood_surface_linked))]
            {
                let _ = (width, height, scene, dark, preset_id);
                None
            }
        }

        /// Open a live Blood rendering surface for `scene`.
        ///
        /// # Panics
        /// Panics if `PORAUI_BLOOD_SURFACE_LIB_DIR` was not set at build time.
        #[must_use]
        pub fn open(width: f32, height: f32, scene: Scene, dark: bool, preset_id: u32) -> Self {
            Self::try_open(width, height, scene, dark, preset_id).expect(
                "poraui_surface_ffi is not linked; set PORAUI_BLOOD_SURFACE_LIB_DIR at build time",
            )
        }

        /// Reconfigure viewport size, scene, appearance, or preset on the live Blood surface.
        pub fn configure(
            &mut self,
            width: f32,
            height: f32,
            scene: Scene,
            dark: bool,
            preset_id: u32,
        ) {
            #[cfg(poraui_blood_surface_linked)]
            self.inner.configure(width, height, scene, dark, preset_id);
            #[cfg(not(poraui_blood_surface_linked))]
            let _ = (width, height, scene, dark, preset_id);
        }

        /// Dispatch one host event and advance Blood's layout/paint frame.
        pub fn step(&mut self, now_ns: u64, kind: HostEventKind, mods: u32, a: i32, b: i32) {
            #[cfg(poraui_blood_surface_linked)]
            self.inner.step(now_ns, kind, mods, a, b);
            #[cfg(not(poraui_blood_surface_linked))]
            let _ = (now_ns, kind, mods, a, b);
        }

        /// Dispatch a full pointer move + down + up click at logical point `(x, y)`.
        pub fn click(&mut self, now_ns: u64, x: f32, y: f32) {
            #[cfg(poraui_blood_surface_linked)]
            self.inner.click(now_ns, x, y);
            #[cfg(not(poraui_blood_surface_linked))]
            let _ = (now_ns, x, y);
        }

        /// Read the complete committed POD [`Frame`] out of Blood's frame buffers.
        #[must_use]
        pub fn read_frame(&self) -> Frame {
            #[cfg(poraui_blood_surface_linked)]
            {
                self.inner.read_frame()
            }
            #[cfg(not(poraui_blood_surface_linked))]
            {
                unreachable!("BloodSurface cannot be constructed when unlinked")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_fixtures_contain_real_blood_button_select_barchart_and_composite_frames() {
        let btn = Frame::canonical_fixture(Scene::Button);
        assert!(btn.quads.len() >= 4, "Button scene has page + 3 buttons");
        assert!(btn.runs.len() >= 3, "Button scene has 3 labels");
        let btn_labels: Vec<&str> = btn.runs.iter().map(|r| btn.text_of(r)).collect();
        assert!(btn_labels.contains(&"Save changes"), "got {btn_labels:?}");
        assert!(btn_labels.contains(&"Preview"), "got {btn_labels:?}");
        assert!(btn_labels.contains(&"Reset"), "got {btn_labels:?}");
        let btn_a11y: Vec<&str> = btn.a11y.iter().map(|n| btn.a11y_label(n)).collect();
        assert!(btn_a11y.contains(&"Save changes"), "got a11y {btn_a11y:?}");

        let sel = Frame::canonical_fixture(Scene::Select);
        assert!(!sel.quads.is_empty());
        assert!(!sel.strokes.is_empty(), "Select emits chevron strokes");
        assert!(!sel.runs.is_empty());
        assert!(!sel.names.is_empty(), "Select exports A11y names plane");

        let bars = Frame::canonical_fixture(Scene::BarChart);
        assert!(bars.quads.len() >= 10, "BarChart emits plot + Q1..Q4 bars");
        assert!((bars.quads[0].rect[2] - 640.0).abs() < 0.5);
        assert!((bars.quads[0].rect[3] - 320.0).abs() < 0.5);
        let bar_labels: Vec<&str> = bars.runs.iter().map(|r| bars.text_of(r)).collect();
        assert!(bar_labels.contains(&"Q1"), "got {bar_labels:?}");
        assert!(bar_labels.contains(&"Q4"), "got {bar_labels:?}");
        assert!(bar_labels.contains(&"Orders"), "got {bar_labels:?}");
        let bar_a11y: Vec<&str> = bars.a11y.iter().map(|n| bars.a11y_label(n)).collect();
        assert!(bar_a11y.contains(&"Orders"), "got a11y {bar_a11y:?}");
        assert!(bar_a11y.contains(&"Returns"), "got a11y {bar_a11y:?}");

        let comp = Frame::canonical_fixture(Scene::Composite);
        assert!(comp.quads.len() >= 12);
        let comp_labels: Vec<&str> = comp.runs.iter().map(|r| comp.text_of(r)).collect();
        assert!(
            comp_labels.contains(&"Deploy Pora.UI"),
            "got {comp_labels:?}"
        );
        let comp_a11y: Vec<&str> = comp.a11y.iter().map(|n| comp.a11y_label(n)).collect();
        assert!(
            comp_a11y.contains(&"Deploy Pora.UI"),
            "got a11y {comp_a11y:?}"
        );
    }

    #[test]
    fn linear_and_srgb_color_helpers_round_trip() {
        let lin = unpack_linear_f32(0xbe18_35ff);
        let srgb = premul_linear_to_srgb([lin[0], lin[1], lin[2], lin[3]]);
        assert!((srgb[0] - 0xbe as f32 / 255.0).abs() < 0.01);
        assert!((srgb[1] - 0x18 as f32 / 255.0).abs() < 0.01);
        assert!((srgb[2] - 0x35 as f32 / 255.0).abs() < 0.01);
        assert!((srgb[3] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn clip_arc_gradient_and_overlay_decoders_match_blood_engine_contract() {
        let mut frame = Frame::canonical_fixture(Scene::Button);
        frame.clips = vec![
            ClipRect {
                rect: [10.0, 20.0, 100.0, 40.0],
                radii: [4.0; 4],
            },
            ClipRect {
                rect: [5.0, 5.0, 50.0, 50.0],
                radii: [0.0; 4],
            },
        ];
        assert_eq!(frame.clip_rect(0), Some(&frame.clips[0]));
        assert_eq!(frame.clip_rect(1), Some(&frame.clips[1]));
        assert_eq!(frame.clip_rect(NO_CLIP), None);
        assert_eq!(frame.clip_rect(2), None);

        let arc_stroke = Stroke {
            p0: [100.0, 100.0],
            ctrl: [0.0, std::f32::consts::FRAC_PI_2],
            p1: [20.0, 0.0],
            half_width: 2.0,
            ink: [1.0, 0.0, 0.0, 1.0],
            kind: 2,
            clip_ix: NO_CLIP,
        };
        let arc = arc_stroke.arc().expect("valid circular arc");
        assert_eq!(arc.center, [100.0, 100.0]);
        assert!((arc.radius - 20.0).abs() < 1e-6);
        let pts = arc_stroke.sample_polyline(2.0);
        assert!(pts.len() >= 9);
        assert!((pts[0][0] - 120.0).abs() < 1e-3 && (pts[0][1] - 100.0).abs() < 1e-3);
        let last = *pts.last().expect("arc endpoint");
        assert!((last[0] - 100.0).abs() < 1e-3 && (last[1] - 120.0).abs() < 1e-3);

        let grad_quad = Quad {
            rect: [0.0, 0.0, 100.0, 20.0],
            clip: [0.0; 4],
            radii: [0.0; 4],
            border_w: 0.0,
            fill: [0.0, 0.0, 0.0, 0.0],
            border_color: [1.0, 0.0, 0.0, 1.0],
            shadow_blur: 1.0,
            shadow_dy: 0.0,
            flags: QUAD_GRADIENT,
        };
        let (c0, c1, vertical) = grad_quad
            .gradient_stops_linear()
            .expect("gradient stops decoded even with transparent start");
        assert!(vertical);
        assert_eq!(c0[3], 0.0);
        assert_eq!(c1[3], 1.0);

        let overlay_run = TextRun {
            rect: [0.0, 0.0, 80.0, 20.0],
            clip: [0.0; 4],
            shift: [0.0; 2],
            size_pt: 14.0,
            byte_off: 0,
            byte_len: 0,
            rgba: 0xffff_ffff,
            face_align: RUN_OVERLAY | 1,
        };
        assert!(overlay_run.is_overlay());
        assert_eq!(overlay_run.align(), 1);
    }

    #[test]
    fn surface_drop_order_closes_inner_before_leaving_thread() {
        use std::cell::RefCell;
        use std::rc::Rc;

        struct Inner(Rc<RefCell<Vec<&'static str>>>);
        impl Drop for Inner {
            fn drop(&mut self) {
                self.0.borrow_mut().push("inner_close");
            }
        }
        struct Guard(Rc<RefCell<Vec<&'static str>>>);
        impl Drop for Guard {
            fn drop(&mut self) {
                self.0.borrow_mut().push("thread_leave");
            }
        }
        struct MirrorSurface {
            _inner: Inner,
            _guard: Guard,
        }

        let log = Rc::new(RefCell::new(Vec::new()));
        {
            let _s = MirrorSurface {
                _inner: Inner(Rc::clone(&log)),
                _guard: Guard(Rc::clone(&log)),
            };
        }
        assert_eq!(*log.borrow(), vec!["inner_close", "thread_leave"]);
    }

    #[cfg(feature = "blood-ffi")]
    #[test]
    fn live_blood_surface_dll_renders_all_scenes_and_handles_real_pointer_clicks() {
        if std::env::var_os("PORAUI_BLOOD_SURFACE_LIB_DIR").is_some() {
            assert!(
                ffi::BloodSurface::is_linked(),
                "PORAUI_BLOOD_SURFACE_LIB_DIR is set but poraui_surface_ffi was not linked"
            );
        }
        let Some(mut surface) = ffi::BloodSurface::try_open(520.0, 120.0, Scene::Button, false, 0)
        else {
            return;
        };

        surface.step(1_000_000, HostEventKind::Tick, 0, 0, 0);
        let before = surface.read_frame();
        assert_eq!(before.clicks, 0);
        assert!(
            before
                .runs
                .iter()
                .any(|r| before.text_of(r) == "Save changes")
        );
        assert!(
            before
                .a11y
                .iter()
                .any(|n| before.a11y_label(n) == "Save changes"),
            "expected 'Save changes' in A11y names plane"
        );

        // Click the primary button directly via Blood's A11y bounds!
        let primary = before.a11y.first().expect("primary button a11y node");
        surface.click(
            2_000_000,
            primary.rect[0] + primary.rect[2] * 0.5,
            primary.rect[1] + primary.rect[3] * 0.5,
        );
        let after = surface.read_frame();
        assert_eq!(after.clicks, 1);
        assert!(
            after.runs.iter().any(|r| after.text_of(r) == "Saved (1)"),
            "expected Blood button label to update to 'Saved (1)', got {:?}",
            after
                .runs
                .iter()
                .map(|r| after.text_of(r))
                .collect::<Vec<_>>()
        );

        // Live BarChart in Dark Poracode theme — verify EV_RESIZE applied full 640x320 viewport!
        surface.configure(640.0, 320.0, Scene::BarChart, true, 1);
        surface.step(6_000_000, HostEventKind::Tick, 0, 0, 0);
        let chart = surface.read_frame();
        assert!(chart.quads.len() >= 10);
        assert!(
            (chart.quads[0].rect[2] - 640.0).abs() < 0.5
                && (chart.quads[0].rect[3] - 320.0).abs() < 0.5,
            "expected resized 640x320 root quad, got {:?}",
            chart.quads[0].rect
        );
        assert!(chart.runs.iter().any(|r| chart.text_of(r) == "Q1"));
        assert!(chart.runs.iter().any(|r| chart.text_of(r) == "Orders"));
        assert!(
            chart.a11y.iter().any(|n| chart.a11y_label(n) == "Returns"),
            "expected clean 'Returns' label in Blood A11y names plane"
        );
    }

    #[cfg(all(feature = "blood-ffi", poraui_blood_surface_linked))]
    #[test]
    #[ignore = "Fixture regeneration helper: run explicitly with --ignored when updating Blood surface fixtures"]
    fn regenerate_canonical_fixtures() {
        #[derive(Serialize)]
        struct FixtureBundle {
            abi_version: u32,
            scenes: Vec<Frame>,
        }
        let specs = [
            (Scene::Button, 520.0f32, 120.0f32, false, 0u32),
            (Scene::Select, 480.0, 320.0, false, 0),
            (Scene::BarChart, 640.0, 320.0, true, 1),
            (Scene::Composite, 640.0, 360.0, false, 0),
        ];
        let mut scenes = Vec::with_capacity(specs.len());
        for (scene, w, h, dark, preset) in specs {
            let mut surf = ffi::BloodSurface::open(w, h, scene, dark, preset);
            surf.step(1_000_000, HostEventKind::Tick, 0, 0, 0);
            scenes.push(surf.read_frame());
        }
        let bundle = FixtureBundle {
            abi_version: ABI_VERSION,
            scenes,
        };
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("vectors/blood_surface_frames.json");
        let json = serde_json::to_string_pretty(&bundle).expect("serialize fixtures");
        std::fs::write(&path, format!("{json}\n")).expect("write blood_surface_frames.json");
    }
}
