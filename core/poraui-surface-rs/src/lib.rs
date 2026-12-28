//! Engine-agnostic Blood-canonical POD display-list surface bridge for Pora.UI.
//!
//! Blood's `poraui.surface_ffi` renders Pora.UI's canonical components (`Button`, `Select`,
//! `BarChart`, `Switch`, retained dynamic widget trees, and `NativeSlot` embeds) into flat
//! scalar POD planes (`Quad`, `Tri`, `Stroke`, `ClipRect`, `TextRun`, `A11yNode`,
//! `NativeSlotRect`, UTF-8 text & names) and drains typed [`ActionEvent`] callbacks back
//! to the host. Both Rune and GPUI paint these exact frames directly onto their native GPU
//! pipelines and forward real host pointer & keyboard input into Blood.
//!
//! Two execution modes share one typed Rust API:
//! - **Live Blood FFI (`--features blood-ffi` + `PORAUI_BLOOD_SURFACE_LIB_DIR`)**: drives
//!   Blood's compiled `poraui_surface_ffi` in-process (`BloodSurface::try_open` / `open`,
//!   `commit_tree`, `pointer_move/down/up`, `key_down`, `drain_actions`, `read_frame`).
//!   When `--all-features` or `docs.rs` builds without `PORAUI_BLOOD_SURFACE_LIB_DIR`,
//!   `ffi::IS_LINKED` is `false` and `try_open` returns `None`.
//! - **Zero-toolchain default mode**: loads canonical Blood-exported POD frame fixtures
//!   (`vectors/blood_surface_frames.json`) so Rune and GPUI painters can be compiled and tested
//!   on hosts without the Blood compiler installed.

#![forbid(missing_docs)]

pub mod generated;
pub mod tree;

pub use generated::{BLOOD_COMPONENTS, BloodComponentMeta};
use serde::{Deserialize, Serialize};
pub use tree::{
    ActionEvent, ActionKind, BoxAlign, ButtonVariant, ChipVariant, ColorChannel, ColorSpace,
    ControlSize, MAX_TREE_NODES, NodeId, NodeKind, Orientation, SemanticColor, SurfaceLevel,
    TextRole, TreeNodeSpec, WidgetTree,
};

/// `Quad::flags` bit indicating the quad belongs to Blood's overlay layer (`ui.engine.QUAD_OVERLAY`).
pub const QUAD_OVERLAY: u32 = 4;

/// Host-normalized pointer, scroll, and keyboard input forwarded from Rune or GPUI into Blood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BloodInput {
    /// Pointer move in surface-local logical points.
    PointerMove {
        /// Surface-local X coordinate.
        x: f32,
        /// Surface-local Y coordinate.
        y: f32,
    },
    /// Primary pointer press in surface-local logical points.
    PointerDown {
        /// Surface-local X coordinate.
        x: f32,
        /// Surface-local Y coordinate.
        y: f32,
        /// Blood modifier mask (`keys::MOD_*`).
        mods: u32,
    },
    /// Primary pointer release in surface-local logical points.
    PointerUp {
        /// Surface-local X coordinate.
        x: f32,
        /// Surface-local Y coordinate.
        y: f32,
        /// Blood modifier mask (`keys::MOD_*`).
        mods: u32,
    },
    /// Wheel scroll delta in logical points (Blood scroll-offset sign: `+dy` scrolls down).
    Scroll {
        /// Horizontal scroll delta.
        dx: f32,
        /// Vertical scroll delta.
        dy: f32,
        /// Blood modifier mask (`keys::MOD_*`).
        mods: u32,
    },
    /// Key press translated to Blood's `keys::KEY_*` or Unicode scalar + `keys::MOD_*`.
    KeyDown {
        /// Blood key code (`keys::KEY_*` or Unicode scalar).
        key_code: u32,
        /// Blood modifier mask (`keys::MOD_*`).
        mods: u32,
    },
}

/// Canonical C-ABI version shared with `bindings/blood/packages/surface_ffi/surface.blood`.
pub const ABI_VERSION: u32 = 5;

/// Scalar `f32` stride per exported [`Quad`].
pub const QUAD_STRIDE_F32: usize = 23;
/// Scalar `u32` stride per exported [`Quad`] (`flags`).
pub const QUAD_STRIDE_U32: usize = 1;
/// Scalar `f32` stride per exported [`Tri`].
pub const TRI_STRIDE_F32: usize = 18;
/// Scalar `u32` stride per exported [`Tri`] (`[clip_ix, flags]`).
pub const TRI_STRIDE_U32: usize = 2;
/// Scalar `f32` stride per exported [`Stroke`].
pub const STROKE_STRIDE_F32: usize = 11;
/// Scalar `u32` stride per exported [`Stroke`] (`[kind, clip_ix, flags]`).
pub const STROKE_STRIDE_U32: usize = 3;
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
/// Scalar `f32` stride per exported [`NativeSlotRect`].
pub const SLOT_STRIDE_F32: usize = 12;
/// Scalar `u32` stride per exported [`NativeSlotRect`] (`[slot_id, flags]`).
pub const SLOT_STRIDE_U32: usize = 2;
/// Scalar `u32` stride per drained [`ActionEvent`].
pub const ACTION_STRIDE_U32: usize = 6;

/// `NativeSlotRect::flags` bit indicating the slot is visible inside its clip rect.
pub const SURFACE_VISIBLE: u32 = 1;
/// `NativeSlotRect::flags` bit indicating the slot belongs to an overlay layer.
pub const SURFACE_OVERLAY: u32 = 2;

/// Shared Blood `ui.engine.HOST_KEY_*` and modifier wire codes for `HostEventKind::Key`.
pub mod keys {
    /// Tab key (`HOST_KEY_TAB`).
    pub const KEY_TAB: u32 = 9;
    /// Enter / Return key (`HOST_KEY_ENTER`).
    pub const KEY_ENTER: u32 = 13;
    /// Escape key (`HOST_KEY_ESCAPE`).
    pub const KEY_ESCAPE: u32 = 27;
    /// ASCII Space key (`HOST_KEY_SPACE`).
    pub const KEY_SPACE: u32 = 32;
    /// Backspace key (`HOST_KEY_BACKSPACE`).
    pub const KEY_BACKSPACE: u32 = 127;
    /// Up arrow key (`HOST_KEY_UP`, `0xF700`).
    pub const KEY_UP: u32 = 63_232;
    /// Down arrow key (`HOST_KEY_DOWN`, `0xF701`).
    pub const KEY_DOWN: u32 = 63_233;
    /// Left arrow key (`HOST_KEY_LEFT`, `0xF702`).
    pub const KEY_LEFT: u32 = 63_234;
    /// Right arrow key (`HOST_KEY_RIGHT`, `0xF703`).
    pub const KEY_RIGHT: u32 = 63_235;
    /// F1 key (`HOST_KEY_F1`, `F2..F12` follow sequentially `63_236..=63_247`).
    pub const KEY_F1: u32 = 63_236;
    /// Insert key (`HOST_KEY_INSERT`, `0xF727`).
    pub const KEY_INSERT: u32 = 63_271;
    /// Delete key (`HOST_KEY_DELETE`, `0xF728`).
    pub const KEY_DELETE: u32 = 63_272;
    /// Home key (`HOST_KEY_HOME`, `0xF729`).
    pub const KEY_HOME: u32 = 63_273;
    /// End key (`HOST_KEY_END`, `0xF72B`).
    pub const KEY_END: u32 = 63_275;
    /// Page Up key (`HOST_KEY_PAGE_UP`, `0xF72C`).
    pub const KEY_PAGE_UP: u32 = 63_276;
    /// Page Down key (`HOST_KEY_PAGE_DOWN`, `0xF72D`).
    pub const KEY_PAGE_DOWN: u32 = 63_277;
    /// Legacy `ui.tokens.KEY_MENU` code (`U+E013`; Blood's `ui.engine` does not define a dedicated `HOST_KEY_MENU`).
    pub const KEY_MENU: u32 = 57_363;

    /// Shift modifier bit.
    pub const MOD_SHIFT: u32 = 1;
    /// Alt / Option modifier bit.
    pub const MOD_ALT: u32 = 2;
    /// Control modifier bit.
    pub const MOD_CTRL: u32 = 4;
    /// Super / Command / Windows modifier bit.
    pub const MOD_SUPER: u32 = 8;
}

/// Sentinel clip index meaning "unclipped" (`ui.engine.NO_CLIP`).
pub const NO_CLIP: u32 = u32::MAX;
/// `Stroke::flags` bit elevating a stroke onto Blood's overlay layer (`ui.canvas.STROKE_OVERLAY`).
pub const STROKE_OVERLAY: u32 = 4;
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
    /// Host-composed dynamic retained widget tree (`poraui_tree_begin/push_node/commit`).
    Dynamic = 4,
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
            4 => Some(Self::Dynamic),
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
    /// Key press (`EV_KEY = 7`, `a` = Unicode scalar or `keys::KEY_*`).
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
    /// 0-based index into [`Frame::clips`] (`NO_CLIP` / `u32::MAX` = unclipped).
    #[serde(default = "no_clip_default")]
    pub clip_ix: u32,
    /// Blood `TriInst.meta[1]` flags (includes `QUAD_OVERLAY` for overlay triangles).
    #[serde(default)]
    pub flags: u32,
}

impl Tri {
    /// Whether Blood placed this triangle on the overlay layer (`QUAD_OVERLAY`).
    #[must_use]
    pub const fn is_overlay(&self) -> bool {
        (self.flags & QUAD_OVERLAY) != 0
    }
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
    /// Blood `StrokeInst.meta[2]` caps/layer flags (includes `STROKE_OVERLAY`).
    #[serde(default)]
    pub flags: u32,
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

    /// Whether Blood placed this stroke on the overlay layer (`STROKE_OVERLAY`).
    #[must_use]
    pub const fn is_overlay(&self) -> bool {
        (self.flags & STROKE_OVERLAY) != 0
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

/// One laid-out host native embed slot (`ui.web.SurfaceWire`) emitted by Blood.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NativeSlotRect {
    /// Host-chosen slot identifier from [`WidgetTree::native_slot`].
    pub slot_id: u32,
    /// Visibility/overlay flags (`SURFACE_VISIBLE`, `SURFACE_OVERLAY`).
    pub flags: u32,
    /// Laid-out slot rectangle `[x, y, w, h]` in logical points.
    pub rect: [f32; 4],
    /// Corner radii `[tl, tr, br, bl]` in logical points.
    pub radii: [f32; 4],
    /// Ancestor clip rectangle `[x, y, w, h]` (`[0; 4]` if unclipped).
    pub clip: [f32; 4],
}

impl NativeSlotRect {
    /// Whether Blood marked this slot visible inside the viewport/clip stack.
    #[must_use]
    pub const fn is_visible(&self) -> bool {
        (self.flags & SURFACE_VISIBLE) != 0
    }

    /// Whether this slot resides in an overlay layer above normal flow.
    #[must_use]
    pub const fn is_overlay(&self) -> bool {
        (self.flags & SURFACE_OVERLAY) != 0
    }

    /// Whether Blood supplied a positive ancestor clip rectangle.
    #[must_use]
    pub fn has_clip(&self) -> bool {
        self.clip[2] > 0.0 && self.clip[3] > 0.0
    }

    /// Effective clip bounds for mounting a native child view (`self.clip` if positive, else `self.rect`).
    #[must_use]
    pub fn effective_clip(&self) -> [f32; 4] {
        if self.has_clip() {
            self.clip
        } else {
            self.rect
        }
    }

    /// Intersect `self.rect` with `self.clip` (when positive). Returns `None` if the slot
    /// is invisible or clipped down to an empty area (`w <= 0` or `h <= 0`).
    #[must_use]
    pub fn clipped_bounds(&self) -> Option<[f32; 4]> {
        if !self.is_visible() || self.rect[2] <= 0.0 || self.rect[3] <= 0.0 {
            return None;
        }
        if !self.has_clip() {
            return Some(self.rect);
        }
        let x0 = self.rect[0].max(self.clip[0]);
        let y0 = self.rect[1].max(self.clip[1]);
        let x1 = (self.rect[0] + self.rect[2]).min(self.clip[0] + self.clip[2]);
        let y1 = (self.rect[1] + self.rect[3]).min(self.clip[1] + self.clip[3]);
        let w = x1 - x0;
        let h = y1 - y0;
        if w > 0.0 && h > 0.0 {
            Some([x0, y0, w, h])
        } else {
            None
        }
    }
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
    /// Whether Blood's animation/spring clock requested another frame (`hdr.wakeup is .Now`).
    #[serde(default)]
    pub wants_frame: bool,
    /// Rounded rectangle primitives.
    pub quads: Vec<Quad>,
    /// Gouraud triangle primitives.
    pub tris: Vec<Tri>,
    /// Vector stroke primitives (lines, Béziers, arcs).
    pub strokes: Vec<Stroke>,
    /// Clip stack rectangles referenced by 1-based clip indices.
    #[serde(default)]
    pub clips: Vec<ClipRect>,
    /// Laid-out host native child embed slots (`NativeSlot`).
    #[serde(default)]
    pub slots: Vec<NativeSlotRect>,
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

    /// Look up a laid-out [`NativeSlotRect`] by host `slot_id`.
    #[must_use]
    pub fn slot(&self, slot_id: u32) -> Option<&NativeSlotRect> {
        self.slots.iter().find(|s| s.slot_id == slot_id)
    }

    /// Whether Blood placed this text run on the overlay layer (`ui.engine.TextRun.align` bit 7).
    #[must_use]
    pub const fn is_run_in_overlay(&self, run: &TextRun) -> bool {
        run.is_overlay()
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

    /// Load the canonical Phase 3 five-family showcase POD frame fixture
    /// (`WidgetTree::demo_five_families()` exported by Blood `poraui.surface_ffi`).
    #[must_use]
    pub fn canonical_five_families_fixture() -> Self {
        #[derive(Deserialize)]
        struct FixtureBundle {
            abi_version: u32,
            five_families: Frame,
        }
        let bundle: FixtureBundle =
            serde_json::from_str(include_str!("../vectors/blood_surface_frames.json"))
                .expect("valid Blood canonical surface fixtures");
        assert_eq!(bundle.abi_version, ABI_VERSION);
        bundle.five_families
    }

    /// Load the canonical Phase 4 specialized families showcase POD frame fixture
    /// (`WidgetTree::demo_specialized_families()` spanning Colors, Dates, and Table).
    #[must_use]
    pub fn canonical_specialized_families_fixture() -> Self {
        #[derive(Deserialize)]
        struct FixtureBundle {
            abi_version: u32,
            specialized_families: Frame,
        }
        let bundle: FixtureBundle =
            serde_json::from_str(include_str!("../vectors/blood_surface_frames.json"))
                .expect("valid Blood canonical surface fixtures");
        assert_eq!(bundle.abi_version, ABI_VERSION);
        bundle.specialized_families
    }
}

/// Live C-ABI bindings to Blood's compiled `poraui_surface_ffi` library.
#[cfg(feature = "blood-ffi")]
#[allow(unsafe_code)]
pub mod ffi {
    use std::marker::PhantomData;

    use super::{ActionEvent, BloodInput, Frame, HostEventKind, Scene, WidgetTree};

    /// Whether `poraui_surface_ffi` was linked at build time via `PORAUI_BLOOD_SURFACE_LIB_DIR`.
    pub const IS_LINKED: bool = cfg!(poraui_blood_surface_linked);

    #[cfg(poraui_blood_surface_linked)]
    mod native {
        use std::cell::Cell;
        use std::ffi::{CStr, c_char};

        use super::super::{
            A11Y_STRIDE_F32, A11Y_STRIDE_U32, A11yNode, ACTION_STRIDE_U32, ActionEvent, ActionKind,
            CLIP_STRIDE_F32, ClipRect, Frame, HostEventKind, NativeSlotRect, QUAD_STRIDE_F32,
            QUAD_STRIDE_U32, Quad, RUN_STRIDE_F32, RUN_STRIDE_U32, SLOT_STRIDE_F32,
            SLOT_STRIDE_U32, STROKE_STRIDE_F32, STROKE_STRIDE_U32, Scene, Stroke, TRI_STRIDE_F32,
            TRI_STRIDE_U32, TextRun, Tri, WidgetTree,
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

        fn try_fixed_16(v: f32) -> Option<i32> {
            v.is_finite()
                .then(|| (v * 16.0).round().clamp(i32::MIN as f32, i32::MAX as f32) as i32)
        }

        fn sanitize_clip(c: [f32; 4]) -> [f32; 4] {
            if c.iter().all(|v| v.is_finite()) && c[2] > 0.0 && c[3] > 0.0 {
                c
            } else {
                [0.0; 4]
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
            fn poraui_tree_begin(handle: u64) -> bool;
            fn poraui_tree_push_node(
                handle: u64,
                kind: u32,
                parent_id: u32,
                flags: u32,
                aux_a: u32,
                aux_b: u32,
                f0: f32,
                f1: f32,
                f2: f32,
                f3: f32,
                text_ptr: *const u8,
                text_len: usize,
            ) -> u32;
            fn poraui_tree_commit(handle: u64) -> bool;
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
            fn poraui_surface_read_tris(
                handle: u64,
                out_f32_ptr: *mut f32,
                out_f32_len: usize,
                out_u32_ptr: *mut u32,
                out_u32_len: usize,
            ) -> u32;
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
            fn poraui_surface_read_slots(
                handle: u64,
                out_f32_ptr: *mut f32,
                out_f32_len: usize,
                out_u32_ptr: *mut u32,
                out_u32_len: usize,
            ) -> u32;
            fn poraui_surface_drain_actions(
                handle: u64,
                out_u32_ptr: *mut u32,
                out_u32_len: usize,
                out_payload_ptr: *mut u8,
                out_payload_len: usize,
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
            last_counts: [u32; 14],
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
                    last_counts: [0; 14],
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
                let pending = [self.last_counts[12], self.last_counts[13]];
                self.last_counts = [0; 14];
                self.last_counts[12] = pending[0];
                self.last_counts[13] = pending[1];
            }

            pub(super) fn commit_tree(&mut self, tree: &WidgetTree) {
                let began = unsafe { poraui_tree_begin(self.handle) };
                assert_no_trap("poraui_tree_begin");
                assert!(began, "poraui_tree_begin rejected handle");
                for (idx, n) in tree.nodes().iter().enumerate() {
                    let bytes = n.text.as_bytes();
                    let id = unsafe {
                        poraui_tree_push_node(
                            self.handle,
                            n.kind as u32,
                            n.parent.raw(),
                            n.flags,
                            n.aux_a,
                            n.aux_b,
                            n.f0,
                            n.f1,
                            n.f2,
                            n.f3,
                            bytes.as_ptr(),
                            bytes.len(),
                        )
                    };
                    assert_no_trap("poraui_tree_push_node");
                    assert_eq!(
                        id as usize,
                        idx + 1,
                        "poraui_tree_push_node returned unexpected node_id {id} at index {idx}"
                    );
                }
                let committed = unsafe { poraui_tree_commit(self.handle) };
                assert_no_trap("poraui_tree_commit");
                assert!(committed, "poraui_tree_commit rejected tree");
                self.scene = Scene::Dynamic;
                let pending = [self.last_counts[12], self.last_counts[13]];
                self.last_counts = [0; 14];
                self.last_counts[12] = pending[0];
                self.last_counts[13] = pending[1];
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

            pub(super) fn pointer_move(&mut self, now_ns: u64, x: f32, y: f32) {
                let (Some(fx), Some(fy)) = (try_fixed_16(x), try_fixed_16(y)) else {
                    return;
                };
                self.step(now_ns, HostEventKind::Move, 0, fx, fy);
            }

            pub(super) fn pointer_down(&mut self, now_ns: u64, x: f32, y: f32, mods: u32) {
                let (Some(fx), Some(fy)) = (try_fixed_16(x), try_fixed_16(y)) else {
                    return;
                };
                self.step(now_ns, HostEventKind::Down, mods, fx, fy);
            }

            pub(super) fn pointer_up(&mut self, now_ns: u64, x: f32, y: f32, mods: u32) {
                let (Some(fx), Some(fy)) = (try_fixed_16(x), try_fixed_16(y)) else {
                    return;
                };
                self.step(now_ns, HostEventKind::Up, mods, fx, fy);
            }

            pub(super) fn scroll(&mut self, now_ns: u64, dx: f32, dy: f32, mods: u32) {
                let (Some(fdx), Some(fdy)) = (try_fixed_16(dx), try_fixed_16(dy)) else {
                    return;
                };
                self.step(now_ns, HostEventKind::Scroll, mods, fdx, fdy);
            }

            pub(super) fn wants_frame(&self) -> bool {
                self.last_counts[9] != 0
            }

            pub(super) fn scene(&self) -> Scene {
                self.scene
            }

            pub(super) fn dark(&self) -> bool {
                self.dark
            }

            pub(super) fn preset_id(&self) -> u32 {
                self.preset_id
            }

            pub(super) fn key_down(&mut self, now_ns: u64, key_code: u32, mods: u32) {
                self.step(now_ns, HostEventKind::Key, mods, key_code as i32, 0);
            }

            pub(super) fn click(&mut self, now_ns: u64, x: f32, y: f32) {
                self.pointer_move(now_ns, x, y);
                self.pointer_down(now_ns.saturating_add(1_000_000), x, y, 0);
                self.pointer_up(now_ns.saturating_add(2_000_000), x, y, 0);
            }

            pub(super) fn drain_actions(&mut self) -> Vec<ActionEvent> {
                let count = self.last_counts[12] as usize;
                let payload_len = self.last_counts[13] as usize;
                if count == 0 {
                    return Vec::new();
                }
                let u_len = count
                    .checked_mul(ACTION_STRIDE_U32)
                    .expect("action buffer overflow");
                let mut ubuf = vec![0u32; u_len];
                let mut pbuf = vec![0u8; payload_len.max(1)];
                let got = (unsafe {
                    poraui_surface_drain_actions(
                        self.handle,
                        ubuf.as_mut_ptr(),
                        ubuf.len(),
                        pbuf.as_mut_ptr(),
                        payload_len,
                    )
                } as usize)
                    .min(count);
                assert_no_trap("poraui_surface_drain_actions");
                self.last_counts[12] = 0;
                self.last_counts[13] = 0;

                let mut out = Vec::with_capacity(got);
                for i in 0..got {
                    let uo = i * ACTION_STRIDE_U32;
                    let off = ubuf[uo + 3] as usize;
                    let len = ubuf[uo + 4] as usize;
                    let end = off.saturating_add(len).min(payload_len);
                    let payload = if off <= end && len > 0 {
                        String::from_utf8_lossy(&pbuf[off..end]).into_owned()
                    } else {
                        String::new()
                    };
                    out.push(ActionEvent {
                        node_id: ubuf[uo],
                        action_id: ubuf[uo + 1],
                        kind: ActionKind::from_wire(ubuf[uo + 2]),
                        value: ubuf[uo + 5] as i32,
                        payload,
                    });
                }
                out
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
                let nsl = self.last_counts[11] as usize;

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
                            clip: sanitize_clip([
                                fbuf[o + 4],
                                fbuf[o + 5],
                                fbuf[o + 6],
                                fbuf[o + 7],
                            ]),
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
                    let u_len = nt
                        .checked_mul(TRI_STRIDE_U32)
                        .expect("tri u32 buffer overflow");
                    let mut buf = vec![0.0f32; f_len];
                    let mut ubuf = vec![0u32; u_len];
                    let got = (unsafe {
                        poraui_surface_read_tris(
                            self.handle,
                            buf.as_mut_ptr(),
                            buf.len(),
                            ubuf.as_mut_ptr(),
                            ubuf.len(),
                        )
                    } as usize)
                        .min(nt);
                    assert_no_trap("poraui_surface_read_tris");
                    for i in 0..got {
                        let o = i * TRI_STRIDE_F32;
                        let uo = i * TRI_STRIDE_U32;
                        tris.push(Tri {
                            a: [buf[o], buf[o + 1]],
                            b: [buf[o + 2], buf[o + 3]],
                            c: [buf[o + 4], buf[o + 5]],
                            ink_a: [buf[o + 6], buf[o + 7], buf[o + 8], buf[o + 9]],
                            ink_b: [buf[o + 10], buf[o + 11], buf[o + 12], buf[o + 13]],
                            ink_c: [buf[o + 14], buf[o + 15], buf[o + 16], buf[o + 17]],
                            clip_ix: ubuf[uo],
                            flags: ubuf[uo + 1],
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
                            flags: ubuf[uo + 2],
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

                let mut slots = Vec::with_capacity(nsl);
                if nsl > 0 {
                    let f_len = nsl
                        .checked_mul(SLOT_STRIDE_F32)
                        .expect("slot f32 buffer overflow");
                    let u_len = nsl
                        .checked_mul(SLOT_STRIDE_U32)
                        .expect("slot u32 buffer overflow");
                    let mut fbuf = vec![0.0f32; f_len];
                    let mut ubuf = vec![0u32; u_len];
                    let got = (unsafe {
                        poraui_surface_read_slots(
                            self.handle,
                            fbuf.as_mut_ptr(),
                            fbuf.len(),
                            ubuf.as_mut_ptr(),
                            ubuf.len(),
                        )
                    } as usize)
                        .min(nsl);
                    assert_no_trap("poraui_surface_read_slots");
                    for i in 0..got {
                        let o = i * SLOT_STRIDE_F32;
                        let uo = i * SLOT_STRIDE_U32;
                        slots.push(NativeSlotRect {
                            slot_id: ubuf[uo],
                            flags: ubuf[uo + 1],
                            rect: [fbuf[o], fbuf[o + 1], fbuf[o + 2], fbuf[o + 3]],
                            radii: [fbuf[o + 4], fbuf[o + 5], fbuf[o + 6], fbuf[o + 7]],
                            clip: sanitize_clip([
                                fbuf[o + 8],
                                fbuf[o + 9],
                                fbuf[o + 10],
                                fbuf[o + 11],
                            ]),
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
                            clip: sanitize_clip([fb[fo + 4], fb[fo + 5], fb[fo + 6], fb[fo + 7]]),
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
                    wants_frame: self.last_counts[9] != 0,
                    quads,
                    tris,
                    strokes,
                    clips,
                    slots,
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

        /// Commit a dynamic [`WidgetTree`] into Blood's retained tree runtime and activate `Scene::Dynamic`.
        pub fn commit_tree(&mut self, tree: &WidgetTree) {
            #[cfg(poraui_blood_surface_linked)]
            self.inner.commit_tree(tree);
            #[cfg(not(poraui_blood_surface_linked))]
            let _ = tree;
        }

        /// Dispatch one host event and advance Blood's layout/paint frame.
        pub fn step(&mut self, now_ns: u64, kind: HostEventKind, mods: u32, a: i32, b: i32) {
            #[cfg(poraui_blood_surface_linked)]
            self.inner.step(now_ns, kind, mods, a, b);
            #[cfg(not(poraui_blood_surface_linked))]
            let _ = (now_ns, kind, mods, a, b);
        }

        /// Forward a host pointer move event at logical point `(x, y)`.
        pub fn pointer_move(&mut self, now_ns: u64, x: f32, y: f32) {
            #[cfg(poraui_blood_surface_linked)]
            self.inner.pointer_move(now_ns, x, y);
            #[cfg(not(poraui_blood_surface_linked))]
            let _ = (now_ns, x, y);
        }

        /// Forward a host primary pointer press event at logical point `(x, y)`.
        pub fn pointer_down(&mut self, now_ns: u64, x: f32, y: f32, mods: u32) {
            #[cfg(poraui_blood_surface_linked)]
            self.inner.pointer_down(now_ns, x, y, mods);
            #[cfg(not(poraui_blood_surface_linked))]
            let _ = (now_ns, x, y, mods);
        }

        /// Forward a host primary pointer release event at logical point `(x, y)`.
        pub fn pointer_up(&mut self, now_ns: u64, x: f32, y: f32, mods: u32) {
            #[cfg(poraui_blood_surface_linked)]
            self.inner.pointer_up(now_ns, x, y, mods);
            #[cfg(not(poraui_blood_surface_linked))]
            let _ = (now_ns, x, y, mods);
        }

        /// Forward a host wheel scroll delta `(dx, dy)` in logical points.
        pub fn scroll(&mut self, now_ns: u64, dx: f32, dy: f32, mods: u32) {
            #[cfg(poraui_blood_surface_linked)]
            self.inner.scroll(now_ns, dx, dy, mods);
            #[cfg(not(poraui_blood_surface_linked))]
            let _ = (now_ns, dx, dy, mods);
        }

        /// Forward a host key-down event (`key_code` = Unicode scalar or `keys::KEY_*`).
        pub fn key_down(&mut self, now_ns: u64, key_code: u32, mods: u32) {
            #[cfg(poraui_blood_surface_linked)]
            self.inner.key_down(now_ns, key_code, mods);
            #[cfg(not(poraui_blood_surface_linked))]
            let _ = (now_ns, key_code, mods);
        }

        /// Dispatch a full pointer move + down + up click at logical point `(x, y)`.
        pub fn click(&mut self, now_ns: u64, x: f32, y: f32) {
            #[cfg(poraui_blood_surface_linked)]
            self.inner.click(now_ns, x, y);
            #[cfg(not(poraui_blood_surface_linked))]
            let _ = (now_ns, x, y);
        }

        /// Drain all queued semantic [`ActionEvent`]s emitted by Blood since the last drain.
        pub fn drain_actions(&mut self) -> Vec<ActionEvent> {
            #[cfg(poraui_blood_surface_linked)]
            {
                self.inner.drain_actions()
            }
            #[cfg(not(poraui_blood_surface_linked))]
            {
                Vec::new()
            }
        }

        /// Whether Blood's spring/animation scheduler requested another frame after the last step.
        #[must_use]
        pub fn wants_frame(&self) -> bool {
            #[cfg(poraui_blood_surface_linked)]
            {
                self.inner.wants_frame()
            }
            #[cfg(not(poraui_blood_surface_linked))]
            {
                false
            }
        }

        /// Read the complete committed POD [`Frame`] out of Blood's frame buffers.
        ///
        /// Call [`Self::step`] (or an input method) after [`Self::open`], [`Self::configure`],
        /// or [`Self::commit_tree`] before reading a fresh frame.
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

    /// Unified stateful live Blood surface controller shared across Rune and GPUI hosts.
    ///
    /// Manages monotonic frame timestamps, retained [`WidgetTree`] commits, viewport
    /// resizing, spring animation ticks (`wants_frame`), [`BloodInput`] dispatch,
    /// semantic [`ActionEvent`] draining, and the latest painted `Arc<Frame>` with
    /// monotonic revision tracking.
    pub struct LiveBloodSurface {
        surface: BloodSurface,
        frame: std::sync::Arc<Frame>,
        frame_rev: u64,
        now_ns: u64,
    }

    impl LiveBloodSurface {
        /// Open a live Blood surface if `poraui_surface_ffi` was linked at build time.
        #[must_use]
        pub fn try_open(
            width: f32,
            height: f32,
            scene: Scene,
            dark: bool,
            preset_id: u32,
        ) -> Option<Self> {
            let mut surface = BloodSurface::try_open(width, height, scene, dark, preset_id)?;
            surface.step(1_000_000, HostEventKind::Tick, 0, 0, 0);
            let frame = std::sync::Arc::new(surface.read_frame());
            Some(Self {
                surface,
                frame,
                frame_rev: 1,
                now_ns: 1_000_000,
            })
        }

        /// Open a live Blood surface, panicking if `PORAUI_BLOOD_SURFACE_LIB_DIR` was not set.
        #[must_use]
        pub fn open(width: f32, height: f32, scene: Scene, dark: bool, preset_id: u32) -> Self {
            Self::try_open(width, height, scene, dark, preset_id).expect(
                "poraui_surface_ffi is not linked; set PORAUI_BLOOD_SURFACE_LIB_DIR at build time",
            )
        }

        /// Resize the surface viewport (preserving current scene, dark mode, and preset),
        /// refresh [`Frame`], and return any drained semantic [`ActionEvent`]s.
        pub fn resize(&mut self, width: f32, height: f32) -> Vec<ActionEvent> {
            #[cfg(poraui_blood_surface_linked)]
            {
                let scene = self.surface.inner.scene();
                let dark = self.surface.inner.dark();
                let preset_id = self.surface.inner.preset_id();
                self.surface
                    .configure(width, height, scene, dark, preset_id);
                self.tick(self.now_ns.saturating_add(1_000_000))
            }
            #[cfg(not(poraui_blood_surface_linked))]
            {
                let _ = (width, height);
                Vec::new()
            }
        }

        /// Reconfigure viewport, scene, dark appearance, or theme preset, refresh [`Frame`],
        /// and return any drained semantic [`ActionEvent`]s.
        pub fn configure(
            &mut self,
            width: f32,
            height: f32,
            scene: Scene,
            dark: bool,
            preset_id: u32,
        ) -> Vec<ActionEvent> {
            self.surface
                .configure(width, height, scene, dark, preset_id);
            self.tick(self.now_ns.saturating_add(1_000_000))
        }

        /// Commit a dynamic [`WidgetTree`], refresh the cached [`Frame`], and return any
        /// drained semantic [`ActionEvent`]s.
        pub fn commit_tree(&mut self, tree: &WidgetTree) -> Vec<ActionEvent> {
            self.surface.commit_tree(tree);
            self.tick(self.now_ns.saturating_add(1_000_000))
        }

        /// Advance Blood's frame clock to `now_ns` (monotonic) for spring animations and refresh [`Frame`].
        pub fn tick(&mut self, now_ns: u64) -> Vec<ActionEvent> {
            self.now_ns = now_ns.max(self.now_ns);
            self.surface.step(self.now_ns, HostEventKind::Tick, 0, 0, 0);
            let actions = self.surface.drain_actions();
            self.frame = std::sync::Arc::new(self.surface.read_frame());
            self.frame_rev = self.frame_rev.wrapping_add(1);
            actions
        }

        /// Forward a [`BloodInput`] event at an explicit monotonic timestamp `now_ns`,
        /// drain semantic [`ActionEvent`]s, and refresh [`Frame`].
        pub fn apply_input_at(&mut self, now_ns: u64, input: BloodInput) -> Vec<ActionEvent> {
            self.now_ns = now_ns.max(self.now_ns);
            match input {
                BloodInput::PointerMove { x, y } => self.surface.pointer_move(self.now_ns, x, y),
                BloodInput::PointerDown { x, y, mods } => {
                    self.surface.pointer_down(self.now_ns, x, y, mods);
                }
                BloodInput::PointerUp { x, y, mods } => {
                    self.surface.pointer_up(self.now_ns, x, y, mods);
                }
                BloodInput::Scroll { dx, dy, mods } => {
                    self.surface.scroll(self.now_ns, dx, dy, mods);
                }
                BloodInput::KeyDown { key_code, mods } => {
                    self.surface.key_down(self.now_ns, key_code, mods);
                }
            }
            let actions = self.surface.drain_actions();
            self.frame = std::sync::Arc::new(self.surface.read_frame());
            self.frame_rev = self.frame_rev.wrapping_add(1);
            actions
        }

        /// Forward a [`BloodInput`] event using an internal +1 ms monotonic tick,
        /// drain semantic [`ActionEvent`]s, and refresh [`Frame`].
        pub fn apply_input(&mut self, input: BloodInput) -> Vec<ActionEvent> {
            let next = self.now_ns.saturating_add(1_000_000);
            self.apply_input_at(next, input)
        }

        /// Whether Blood's animation/spring scheduler wants another [`Self::tick`] frame.
        #[must_use]
        pub fn wants_frame(&self) -> bool {
            self.surface.wants_frame()
        }

        /// Borrow the latest committed Blood [`Frame`].
        #[must_use]
        pub fn frame(&self) -> &Frame {
            &self.frame
        }

        /// Cheaply share the latest committed Blood [`Frame`] without cloning its planes.
        #[must_use]
        pub fn frame_arc(&self) -> std::sync::Arc<Frame> {
            std::sync::Arc::clone(&self.frame)
        }

        /// Monotonic revision incremented every time [`Self::frame`] is refreshed.
        #[must_use]
        pub fn frame_rev(&self) -> u64 {
            self.frame_rev
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_fixtures_contain_real_blood_scenes_and_dynamic_native_slot_tree() {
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

        let dyn_frame = Frame::canonical_fixture(Scene::Dynamic);
        assert!(
            dyn_frame.quads.len() >= 14,
            "Dynamic dashboard emits Button + Switch + Select + BarChart quads"
        );
        let dyn_labels: Vec<&str> = dyn_frame
            .runs
            .iter()
            .map(|r| dyn_frame.text_of(r))
            .collect();
        assert!(dyn_labels.contains(&"Run build"), "got {dyn_labels:?}");
        assert!(dyn_labels.contains(&"Orders"), "got {dyn_labels:?}");
        let slot = dyn_frame
            .slot(77)
            .expect("Dynamic dashboard exports NativeSlot 77");
        assert!(slot.is_visible());
        assert!((slot.rect[2] - 240.0).abs() < 0.5);
        assert!((slot.rect[3] - 64.0).abs() < 0.5);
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
            flags: 0,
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
    fn live_blood_surface_dll_renders_dynamic_tree_drains_actions_and_exports_native_slots() {
        if std::env::var_os("PORAUI_BLOOD_SURFACE_LIB_DIR").is_some() {
            assert!(
                ffi::BloodSurface::is_linked(),
                "PORAUI_BLOOD_SURFACE_LIB_DIR is set but poraui_surface_ffi was not linked"
            );
        }
        let Some(mut surface) = ffi::BloodSurface::try_open(680.0, 520.0, Scene::Dynamic, false, 0)
        else {
            return;
        };

        let tree = WidgetTree::demo_dashboard(0, "blood");
        surface.commit_tree(&tree);
        surface.step(1_000_000, HostEventKind::Tick, 0, 0, 0);
        let frame = surface.read_frame();

        assert!(frame.runs.iter().any(|r| frame.text_of(r) == "Run build"));
        assert!(frame.runs.iter().any(|r| frame.text_of(r) == "Q1"));
        let slot = frame.slot(77).expect("NativeSlot 77 laid out by Blood");
        assert!(slot.is_visible());
        assert!((slot.rect[2] - 240.0).abs() < 0.5);
        assert!((slot.rect[3] - 64.0).abs() < 0.5);

        // Click the dynamic primary button and verify drained action + dynamic re-commit!
        let run_btn = frame
            .a11y
            .iter()
            .find(|n| frame.a11y_label(n) == "Run build")
            .expect("Run build a11y target");
        surface.click(
            2_000_000,
            run_btn.rect[0] + run_btn.rect[2] * 0.5,
            run_btn.rect[1] + run_btn.rect[3] * 0.5,
        );
        let actions = surface.drain_actions();
        assert_eq!(actions.len(), 1, "expected 1 drained button action");
        assert_eq!(actions[0].action_id, 101);
        assert_eq!(actions[0].kind, ActionKind::ButtonPress);

        // Forward keyboard Enter to activate the focused button again!
        surface.key_down(5_000_000, keys::KEY_ENTER, 0);
        let key_actions = surface.drain_actions();
        assert_eq!(key_actions.len(), 1, "expected Enter key button activation");
        assert_eq!(key_actions[0].action_id, 101);
        assert_eq!(key_actions[0].kind, ActionKind::ButtonPress);

        // Toggle the dynamic Switch via pointer click
        let sw_node = frame
            .a11y
            .iter()
            .find(|n| frame.a11y_label(n) == "Live reload")
            .expect("Live reload switch a11y target");
        surface.click(
            6_000_000,
            sw_node.rect[0] + sw_node.rect[2] * 0.5,
            sw_node.rect[1] + sw_node.rect[3] * 0.5,
        );
        let sw_actions = surface.drain_actions();
        assert!(
            sw_actions
                .iter()
                .any(|a| a.action_id == 201 && a.kind == ActionKind::SwitchToggle && a.value == 0),
            "expected SwitchToggle(checked=0), got {sw_actions:?}"
        );

        // Toggle a BarChart legend series ("Orders") via pointer click -> drains ChartToggle!
        let orders_legend = frame
            .a11y
            .iter()
            .find(|n| frame.a11y_label(n) == "Orders")
            .expect("Orders chart legend a11y target");
        surface.click(
            7_000_000,
            orders_legend.rect[0] + orders_legend.rect[2] * 0.5,
            orders_legend.rect[1] + orders_legend.rect[3] * 0.5,
        );
        let chart_actions = surface.drain_actions();
        assert!(
            chart_actions.iter().any(|a| a.action_id == 401
                && a.kind == ActionKind::ChartToggle
                && a.value == 0
                && a.payload == "Orders"),
            "expected ChartToggle(0, 'Orders'), got {chart_actions:?}"
        );

        // Open the dynamic Select trigger, settle 1 tick, locate the rendered "Rune Binding" popup row, and click it!
        let sel_trigger = frame
            .a11y
            .iter()
            .find(|n| {
                let lbl = frame.a11y_label(n);
                lbl.contains("Target engine") || lbl.contains("Blood (Canonical)")
            })
            .expect("Select trigger a11y target");
        surface.click(
            20_000_000,
            sel_trigger.rect[0] + sel_trigger.rect[2] * 0.5,
            sel_trigger.rect[1] + sel_trigger.rect[3] * 0.5,
        );
        let _ = surface.drain_actions();
        surface.step(300_000_000, HostEventKind::Tick, 0, 0, 0);
        let opened = surface.read_frame();
        assert!(
            opened.quads.iter().any(Quad::is_overlay),
            "expected opened Select popup to emit QUAD_OVERLAY primitives"
        );
        let rune_option = opened
            .runs
            .iter()
            .find(|r| opened.text_of(r) == "Rune Binding")
            .expect("opened Select popup renders 'Rune Binding' text run");
        surface.click(
            310_000_000,
            rune_option.rect[0] + rune_option.rect[2] * 0.5,
            rune_option.rect[1] + rune_option.rect[3] * 0.5,
        );
        let sel_actions = surface.drain_actions();
        assert!(
            sel_actions.iter().any(|a| a.action_id == 301
                && a.kind == ActionKind::SelectChange
                && a.payload == "rune"),
            "expected SelectChange('rune'), got {sel_actions:?}"
        );

        // Verify >64 series cap & empty series do not trap Blood, and non-finite coords don't panic!
        surface.pointer_move(320_000_000, f32::NAN, f32::INFINITY);
        let mut stress = WidgetTree::new();
        let col = stress.col(
            NodeId::ROOT,
            8.0,
            8.0,
            BoxAlign::Start,
            0.0,
            0.0,
            true,
            false,
        );
        let big_chart = stress.bar_chart(col, 999, "Stress", &["A", "B"], f32::INFINITY, 180.0);
        stress.chart_series(big_chart, "Empty", &[]);
        for idx in 0..70 {
            stress.chart_series(big_chart, &format!("S{idx}"), &[1.0, 2.0]);
        }
        surface.commit_tree(&stress);
        surface.step(330_000_000, HostEventKind::Tick, 0, 0, 0);
        assert!(!surface.read_frame().quads.is_empty());

        // Re-commit updated dynamic dashboard ("Built (2)") and verify updated text renders cleanly!
        let updated_tree = WidgetTree::demo_dashboard(2, "rune");
        surface.commit_tree(&updated_tree);
        surface.step(340_000_000, HostEventKind::Tick, 0, 0, 0);
        let updated = surface.read_frame();
        assert!(
            updated
                .runs
                .iter()
                .any(|r| updated.text_of(r) == "Built (2)"),
            "expected re-committed tree label 'Built (2)'"
        );
        assert!(
            updated
                .runs
                .iter()
                .any(|r| updated.text_of(r) == "Rune Binding"),
            "expected Select label 'Rune Binding' after tree re-commit"
        );
    }

    #[test]
    fn generated_blood_catalog_covers_all_five_core_families() {
        assert!(
            BLOOD_COMPONENTS.len() >= 100,
            "expected full Blood component map, got {}",
            BLOOD_COMPONENTS.len()
        );
        for family in [
            "buttons", "forms", "display", "overlays", "charts", "colors", "dates",
        ] {
            let count = BLOOD_COMPONENTS
                .iter()
                .filter(|c| c.family == family && c.node_kind.is_some())
                .count();
            assert!(
                count >= 3,
                "expected at least 3 generated builders in family '{family}', got {count}"
            );
        }
        assert!(
            BLOOD_COMPONENTS
                .iter()
                .any(|c| c.name == "poraui.table" && c.node_kind == Some(NodeKind::Table)),
            "expected poraui.table lowered to NodeKind::Table"
        );

        let tree = WidgetTree::demo_five_families();
        assert!(
            tree.nodes().len() >= 25,
            "expected rich 5-family tree from generated builders, got {} nodes",
            tree.nodes().len()
        );

        let spec_tree = WidgetTree::demo_specialized_families();
        assert!(
            spec_tree.nodes().len() >= 18,
            "expected rich colors/dates/table tree, got {} nodes",
            spec_tree.nodes().len()
        );

        let five = Frame::canonical_five_families_fixture();
        assert!(
            five.quads.len() >= 20,
            "five-family fixture should have rich quads, got {}",
            five.quads.len()
        );
        assert!(
            !five.strokes.is_empty(),
            "five-family fixture should emit vector strokes for charts/controls"
        );
        let labels: Vec<&str> = five.runs.iter().map(|r| five.text_of(r)).collect();
        for expected in [
            "Phase 3 Blood Component Families",
            "Overview",
            "Metrics",
            "Pin panel",
            "Build diagnostics",
            "Enable cache",
            "Blood core active",
            "Snapshot synced",
            "Blood",
        ] {
            assert!(
                labels.contains(&expected),
                "expected '{expected}' in five-family fixture text runs, got {labels:?}"
            );
        }

        let spec = Frame::canonical_specialized_families_fixture();
        assert!(
            spec.quads.len() >= 40,
            "specialized fixture should have rich quads for Colors, Dates, Table, got {}",
            spec.quads.len()
        );
        let spec_labels: Vec<&str> = spec.runs.iter().map(|r| spec.text_of(r)).collect();
        for expected in [
            "Phase 4 Colors, Dates & Table",
            "Engine",
            "Pipeline",
            "Status",
            "Blood",
            "Rune",
            "GPUI",
        ] {
            assert!(
                spec_labels.contains(&expected),
                "expected '{expected}' in specialized fixture text runs, got {spec_labels:?}"
            );
        }
    }

    #[cfg(feature = "blood-ffi")]
    #[test]
    fn live_blood_surface_dll_drives_all_five_generated_component_families() {
        if std::env::var_os("PORAUI_BLOOD_SURFACE_LIB_DIR").is_some() {
            assert!(
                ffi::BloodSurface::is_linked(),
                "PORAUI_BLOOD_SURFACE_LIB_DIR is set but poraui_surface_ffi was not linked"
            );
        }
        let Some(mut surface) = ffi::BloodSurface::try_open(860.0, 720.0, Scene::Dynamic, false, 0)
        else {
            return;
        };

        let tree = WidgetTree::demo_five_families();
        surface.commit_tree(&tree);
        surface.step(1_000_000, HostEventKind::Tick, 0, 0, 0);
        let frame = surface.read_frame();

        assert!(frame.quads.len() >= 20);
        assert!(!frame.strokes.is_empty(), "charts emit vector strokes");
        assert!(
            frame
                .runs
                .iter()
                .any(|r| frame.text_of(r) == "Phase 3 Blood Component Families")
        );
        assert!(frame.runs.iter().any(|r| frame.text_of(r) == "Canonical"));
        assert!(frame.runs.iter().any(|r| frame.text_of(r) == "Cmd+K"));
        assert!(frame.runs.iter().any(|r| frame.text_of(r) == "ABI v3"));
        assert!(
            frame
                .runs
                .iter()
                .any(|r| frame.text_of(r) == "Snapshot synced")
        );

        let click_a11y = |surface: &mut ffi::BloodSurface, ts: u64, label: &str| {
            let f = surface.read_frame();
            let node = f
                .a11y
                .iter()
                .find(|n| f.a11y_label(n) == label || f.a11y_value(n) == label)
                .or_else(|| {
                    f.a11y.iter().find(|n| {
                        f.a11y_label(n).contains(label) || f.a11y_value(n).contains(label)
                    })
                })
                .unwrap_or_else(|| {
                    let all: Vec<(String, String)> = f
                        .a11y
                        .iter()
                        .map(|n| (f.a11y_label(n).to_owned(), f.a11y_value(n).to_owned()))
                        .collect();
                    panic!("missing a11y target '{label}' in {all:?}");
                });
            surface.click(
                ts,
                node.rect[0] + node.rect[2] * 0.5,
                node.rect[1] + node.rect[3] * 0.5,
            );
            surface.drain_actions()
        };

        // 1. Buttons family: Tabs -> TabChange("metrics")
        let tab_actions = click_a11y(&mut surface, 2_000_000, "Metrics");
        assert!(
            tab_actions.iter().any(|a| a.action_id == 501
                && a.kind == ActionKind::TabChange
                && a.payload == "metrics"),
            "expected TabChange('metrics'), got {tab_actions:?}"
        );

        // 2. Buttons family: ToggleButton -> SwitchToggle(1)
        let toggle_actions = click_a11y(&mut surface, 5_000_000, "Pin panel");
        assert!(
            toggle_actions
                .iter()
                .any(|a| a.action_id == 502 && a.kind == ActionKind::SwitchToggle && a.value == 1),
            "expected ToggleButton SwitchToggle(1), got {toggle_actions:?}"
        );

        // 3. Buttons family: Link -> ButtonPress(503)
        let link_actions = click_a11y(&mut surface, 8_000_000, "Docs");
        assert!(
            link_actions
                .iter()
                .any(|a| a.action_id == 503 && a.kind == ActionKind::ButtonPress),
            "expected Link ButtonPress(503), got {link_actions:?}"
        );

        // 4. Buttons family: Disclosure -> DisclosureToggle(1)
        let disc_actions = click_a11y(&mut surface, 11_000_000, "Build diagnostics");
        assert!(
            disc_actions.iter().any(|a| a.action_id == 504
                && a.kind == ActionKind::DisclosureToggle
                && a.value == 1),
            "expected DisclosureToggle(1), got {disc_actions:?}"
        );

        // 5. Forms family: Checkbox -> SwitchToggle(0)
        let cb_actions = click_a11y(&mut surface, 14_000_000, "Enable cache");
        assert!(
            cb_actions
                .iter()
                .any(|a| a.action_id == 601 && a.kind == ActionKind::SwitchToggle && a.value == 0),
            "expected Checkbox SwitchToggle(0), got {cb_actions:?}"
        );

        // 6. Forms family: Input focus + type 'p' -> TextChange("p")
        let _ = click_a11y(&mut surface, 17_000_000, "Filter components");
        surface.key_down(20_000_000, 'p' as u32, 0);
        let input_actions = surface.drain_actions();
        assert!(
            input_actions.iter().any(|a| a.action_id == 602
                && a.kind == ActionKind::TextChange
                && a.payload == "p"),
            "expected Input TextChange('p'), got {input_actions:?}"
        );

        // 7. Forms family: Slider click -> SliderChange
        let slider_actions = click_a11y(&mut surface, 23_000_000, "Opacity");
        assert!(
            slider_actions
                .iter()
                .any(|a| a.action_id == 603 && a.kind == ActionKind::SliderChange),
            "expected SliderChange(603), got {slider_actions:?}"
        );

        // 8. Display & Overlays: Alert dismiss (701) & Toast dismiss (702) -> OverlayDismiss
        let alert_actions = click_a11y(&mut surface, 26_000_000, "Dismiss alert");
        assert!(
            alert_actions
                .iter()
                .any(|a| a.action_id == 701 && a.kind == ActionKind::OverlayDismiss),
            "expected Alert OverlayDismiss(701), got {alert_actions:?}"
        );
        let toast_actions = click_a11y(&mut surface, 29_000_000, "Dismiss notification");
        assert!(
            toast_actions
                .iter()
                .any(|a| a.action_id == 702 && a.kind == ActionKind::OverlayDismiss),
            "expected Toast OverlayDismiss(702), got {toast_actions:?}"
        );

        // 9. Charts family: DonutChart slice legend click -> ChartToggle with slice label ("Blood")!
        let donut_actions = click_a11y(&mut surface, 32_000_000, "Blood");
        assert!(
            donut_actions.iter().any(|a| a.action_id == 802
                && a.kind == ActionKind::ChartToggle
                && a.value == 0
                && a.payload == "Blood"),
            "expected DonutChart slice ChartToggle(0, 'Blood'), got {donut_actions:?}"
        );

        // 10. Overlays & Charts extras: Modal + Dropdown + AreaChart + edge-value Slider safety!
        use crate::generated::{
            AreaChartBuilder, DropdownBuilder, ModalBuilder, SliderBuilder, TextBuilder,
        };
        let mut overlay_tree = WidgetTree::new();
        let stage = overlay_tree.stack(NodeId::ROOT, true, false);
        let col = overlay_tree.col(stage, 12.0, 16.0, BoxAlign::Start, 0.0, 0.0, true, false);
        DropdownBuilder::new(901, "Actions")
            .item("copy", "Copy link", false)
            .item("export", "Export PNG", false)
            .anchor(16.0, 16.0)
            .push(&mut overlay_tree, stage);
        AreaChartBuilder::new(902, "Throughput")
            .categories(["W1", "W2", "W3"])
            .size(300.0, 140.0)
            .series("Requests", &[12.0, 19.0, 27.0])
            .push(&mut overlay_tree, col);
        SliderBuilder::new(904, "InfGuard")
            .value(f32::INFINITY)
            .range(f32::NEG_INFINITY, f32::INFINITY)
            .push(&mut overlay_tree, col);
        let modal = ModalBuilder::new(903, "Confirm deploy")
            .width(360.0)
            .padding(20.0)
            .gap(12.0)
            .push(&mut overlay_tree, stage);
        TextBuilder::body("Ship Phase 3 to staging?").push(&mut overlay_tree, modal);

        surface.commit_tree(&overlay_tree);
        surface.step(40_000_000, HostEventKind::Tick, 0, 0, 0);
        let ov_frame = surface.read_frame();
        assert!(
            ov_frame
                .runs
                .iter()
                .any(|r| ov_frame.text_of(r) == "Confirm deploy"),
            "expected Modal title to render"
        );
        assert!(
            ov_frame.runs.iter().any(|r| ov_frame.text_of(r) == "W1"),
            "expected AreaChart category to render"
        );
        // Escape dismisses open Modal -> OverlayDismiss(903)!
        surface.key_down(45_000_000, keys::KEY_ESCAPE, 0);
        let modal_actions = surface.drain_actions();
        assert!(
            modal_actions
                .iter()
                .any(|a| a.action_id == 903 && a.kind == ActionKind::OverlayDismiss),
            "expected Modal OverlayDismiss(903) on Escape, got {modal_actions:?}"
        );

        // Remove Modal and exercise Dropdown trigger -> open popup -> click "Export PNG"!
        let mut dd_tree = WidgetTree::new();
        let dd_stage = dd_tree.stack(NodeId::ROOT, true, false);
        DropdownBuilder::new(901, "Actions")
            .item("copy", "Copy link", false)
            .item("export", "Export PNG", false)
            .anchor(16.0, 16.0)
            .push(&mut dd_tree, dd_stage);
        surface.commit_tree(&dd_tree);
        surface.step(50_000_000, HostEventKind::Tick, 0, 0, 0);
        let _ = click_a11y(&mut surface, 55_000_000, "Actions");
        surface.step(300_000_000, HostEventKind::Tick, 0, 0, 0);
        let dd_open = surface.read_frame();
        let export_run = dd_open
            .runs
            .iter()
            .find(|r| dd_open.text_of(r) == "Export PNG")
            .expect("opened Dropdown popup renders 'Export PNG'");
        surface.click(
            310_000_000,
            export_run.rect[0] + export_run.rect[2] * 0.5,
            export_run.rect[1] + export_run.rect[3] * 0.5,
        );
        let dd_actions = surface.drain_actions();
        assert!(
            dd_actions.iter().any(|a| a.action_id == 901
                && a.kind == ActionKind::SelectChange
                && a.payload == "export"),
            "expected Dropdown SelectChange('export'), got {dd_actions:?}"
        );
    }

    #[cfg(feature = "blood-ffi")]
    #[test]
    fn live_blood_surface_dll_drives_colors_dates_and_table_families() {
        if std::env::var_os("PORAUI_BLOOD_SURFACE_LIB_DIR").is_some() {
            assert!(
                ffi::BloodSurface::is_linked(),
                "PORAUI_BLOOD_SURFACE_LIB_DIR is set but poraui_surface_ffi was not linked"
            );
        }
        let Some(mut surface) = ffi::BloodSurface::try_open(920.0, 760.0, Scene::Dynamic, false, 0)
        else {
            return;
        };

        let tree = WidgetTree::demo_specialized_families();
        surface.commit_tree(&tree);
        surface.step(1_000_000, HostEventKind::Tick, 0, 0, 0);
        let frame = surface.read_frame();
        assert!(frame.quads.len() >= 40);
        assert!(
            frame
                .runs
                .iter()
                .any(|r| frame.text_of(r) == "Phase 4 Colors, Dates & Table")
        );

        let click_a11y = |surface: &mut ffi::BloodSurface, ts: u64, label: &str| {
            let f = surface.read_frame();
            let node = f
                .a11y
                .iter()
                .find(|n| f.a11y_label(n) == label || f.a11y_value(n) == label)
                .or_else(|| {
                    f.a11y.iter().find(|n| {
                        f.a11y_label(n).contains(label) || f.a11y_value(n).contains(label)
                    })
                })
                .unwrap_or_else(|| {
                    let all: Vec<(String, String)> = f
                        .a11y
                        .iter()
                        .map(|n| (f.a11y_label(n).to_owned(), f.a11y_value(n).to_owned()))
                        .collect();
                    panic!("missing a11y target '{label}' in {all:?}");
                });
            surface.click(
                ts,
                node.rect[0] + node.rect[2] * 0.5,
                node.rect[1] + node.rect[3] * 0.5,
            );
            surface.drain_actions()
        };

        // 1. Colors family: click "#2563EB" swatch -> drains ColorChange("#2563EB")!
        let color_actions = click_a11y(&mut surface, 2_000_000, "#2563EB");
        assert!(
            color_actions.iter().any(|a| a.action_id == 1001
                && a.kind == ActionKind::ColorChange
                && a.payload == "#2563EB"),
            "expected ColorSwatchPicker ColorChange('#2563EB'), got {color_actions:?}"
        );

        // 2. Colors family: click Hue ColorSlider -> drains ColorChange(1003)!
        let cslider_actions = click_a11y(&mut surface, 6_000_000, "Hue");
        assert!(
            cslider_actions
                .iter()
                .any(|a| a.action_id == 1003 && a.kind == ActionKind::ColorChange),
            "expected ColorSlider ColorChange(1003), got {cslider_actions:?}"
        );

        // 3. Dates family: click 2026-12-15 in Calendar -> drains DateChange("2026-12-15")!
        let cal_actions = click_a11y(&mut surface, 10_000_000, "2026-12-15");
        assert!(
            cal_actions.iter().any(|a| a.action_id == 1101
                && a.kind == ActionKind::DateChange
                && a.payload == "2026-12-15"),
            "expected Calendar DateChange('2026-12-15'), got {cal_actions:?}"
        );

        // 3b. Dates family: focus DateField Day segment + ArrowUp -> drains DateChange("2026-12-29")!
        let _ = click_a11y(&mut surface, 14_000_000, "Day");
        surface.key_down(18_000_000, keys::KEY_UP, 0);
        let dfield_actions = surface.drain_actions();

        // 4. Dates family: focus TimeField Hour segment + ArrowUp -> drains TimeChange("10:30")!
        let _ = click_a11y(&mut surface, 22_000_000, "Hour");
        surface.key_down(26_000_000, keys::KEY_UP, 0);
        let time_actions = surface.drain_actions();

        // 5. Table: click "Rune" row -> drains SelectChange(1201, "rune")!
        let row_actions = click_a11y(&mut surface, 30_000_000, "Rune");

        // 6. Table: click sortable "Engine" column header -> drains TableSort(1201, 0, "asc")!
        let sort_actions = click_a11y(&mut surface, 34_000_000, "Engine");

        assert!(
            dfield_actions.iter().any(|a| a.action_id == 1103
                && a.kind == ActionKind::DateChange
                && a.payload == "2026-12-29"),
            "expected DateField DateChange('2026-12-29'), got {dfield_actions:?}"
        );
        assert!(
            time_actions.iter().any(|a| a.action_id == 1104
                && a.kind == ActionKind::TimeChange
                && a.payload == "10:30"),
            "expected TimeField TimeChange('10:30'), got {time_actions:?}"
        );
        assert!(
            row_actions.iter().any(|a| a.action_id == 1201
                && a.kind == ActionKind::SelectChange
                && a.payload == "rune"),
            "expected Table row SelectChange('rune'), got {row_actions:?}"
        );
        assert!(
            sort_actions.iter().any(|a| a.action_id == 1201
                && a.kind == ActionKind::TableSort
                && a.value == 0
                && a.payload == "asc"),
            "expected Table header TableSort(0, 'asc'), got {sort_actions:?}"
        );

        // 7. Root-anchored ColorPicker trigger opens QUAD_OVERLAY panel; Escape closes cleanly!
        let _ = click_a11y(&mut surface, 38_000_000, "Accent #BE1835");
        surface.step(300_000_000, HostEventKind::Tick, 0, 0, 0);
        let cp_open = surface.read_frame();
        assert!(
            cp_open.quads.iter().any(Quad::is_overlay),
            "expected opened ColorPicker popover to emit QUAD_OVERLAY primitives"
        );
        surface.key_down(310_000_000, keys::KEY_ESCAPE, 0);
        let _ = surface.drain_actions();

        // 8. Controlled Table selection clear + controlled TimeField re-commit!
        use crate::generated::{TableBuilder, TimeFieldBuilder};
        let mut ctrl = WidgetTree::new();
        let croot = ctrl.col(
            NodeId::ROOT,
            8.0,
            12.0,
            BoxAlign::Start,
            0.0,
            0.0,
            true,
            false,
        );
        TimeFieldBuilder::new(1104, "14:45")
            .controlled(true)
            .push(&mut ctrl, croot);
        TableBuilder::new(1201)
            .width(480.0)
            .controlled(true)
            .column("Engine", 0.0, true)
            .row("blood", ["Blood"], false, None)
            .row("rune", ["Rune"], false, None)
            .push(&mut ctrl, croot);
        surface.commit_tree(&ctrl);
        surface.step(320_000_000, HostEventKind::Tick, 0, 0, 0);
        let ctrl_frame = surface.read_frame();
        assert!(
            ctrl_frame
                .runs
                .iter()
                .any(|r| ctrl_frame.text_of(r) == "14")
                && ctrl_frame
                    .runs
                    .iter()
                    .any(|r| ctrl_frame.text_of(r) == "45"),
            "expected controlled TimeField re-commit to render 14:45"
        );
    }

    #[cfg(feature = "blood-ffi")]
    #[test]
    fn live_blood_surface_shares_arc_frame_tracks_rev_and_returns_actions() {
        let Some(mut live) = ffi::LiveBloodSurface::try_open(520.0, 240.0, Scene::Button, false, 0)
        else {
            return;
        };
        assert_eq!(live.frame_rev(), 1);
        let f1 = live.frame_arc();
        let f1_again = live.frame_arc();
        assert!(
            std::sync::Arc::ptr_eq(&f1, &f1_again),
            "repeated frame_arc() calls must share the same Arc<Frame> without cloning"
        );

        let resize_actions = live.resize(640.0, 320.0);
        assert!(resize_actions.is_empty());
        assert_eq!(live.frame_rev(), 2);
        let f2 = live.frame_arc();
        assert!(!std::sync::Arc::ptr_eq(&f1, &f2));
        assert!((f2.width - 640.0).abs() < 0.5 && (f2.height - 320.0).abs() < 0.5);

        let cfg_actions = live.configure(680.0, 480.0, Scene::Dynamic, false, 0);
        assert!(cfg_actions.is_empty());
        assert_eq!(live.frame_rev(), 3);

        let commit_actions = live.commit_tree(&WidgetTree::demo_dashboard(0, "blood"));
        assert!(commit_actions.is_empty());
        assert_eq!(live.frame_rev(), 4);
    }

    #[cfg(all(feature = "blood-ffi", poraui_blood_surface_linked))]
    #[test]
    #[ignore = "Fixture regeneration helper: run explicitly with --ignored when updating Blood surface fixtures"]
    fn regenerate_canonical_fixtures() {
        #[derive(Serialize)]
        struct FixtureBundle {
            abi_version: u32,
            scenes: Vec<Frame>,
            five_families: Frame,
            specialized_families: Frame,
        }
        let specs = [
            (Scene::Button, 520.0f32, 120.0f32, false, 0u32),
            (Scene::Select, 480.0, 320.0, false, 0),
            (Scene::BarChart, 640.0, 320.0, true, 1),
            (Scene::Composite, 640.0, 360.0, false, 0),
        ];
        let mut scenes = Vec::with_capacity(specs.len() + 1);
        for (scene, w, h, dark, preset) in specs {
            let mut surf = ffi::BloodSurface::open(w, h, scene, dark, preset);
            surf.step(1_000_000, HostEventKind::Tick, 0, 0, 0);
            scenes.push(surf.read_frame());
        }
        let mut dyn_surf = ffi::BloodSurface::open(680.0, 520.0, Scene::Dynamic, false, 0);
        dyn_surf.commit_tree(&WidgetTree::demo_dashboard(0, "blood"));
        dyn_surf.step(1_000_000, HostEventKind::Tick, 0, 0, 0);
        scenes.push(dyn_surf.read_frame());

        let mut five_surf = ffi::BloodSurface::open(860.0, 720.0, Scene::Dynamic, false, 0);
        five_surf.commit_tree(&WidgetTree::demo_five_families());
        five_surf.step(1_000_000, HostEventKind::Tick, 0, 0, 0);
        let five_families = five_surf.read_frame();

        let mut spec_surf = ffi::BloodSurface::open(920.0, 760.0, Scene::Dynamic, false, 0);
        spec_surf.commit_tree(&WidgetTree::demo_specialized_families());
        spec_surf.step(1_000_000, HostEventKind::Tick, 0, 0, 0);
        let specialized_families = spec_surf.read_frame();

        let bundle = FixtureBundle {
            abi_version: ABI_VERSION,
            scenes,
            five_families,
            specialized_families,
        };
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("vectors/blood_surface_frames.json");
        let json = serde_json::to_string_pretty(&bundle).expect("serialize fixtures");
        std::fs::write(&path, format!("{json}\n")).expect("write blood_surface_frames.json");
    }
}
