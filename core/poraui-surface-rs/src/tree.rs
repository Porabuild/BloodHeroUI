//! Retained dynamic widget-tree builder and semantic action types for Pora.UI's
//! single-Blood-source-of-truth architecture (Phases 2–4).

use serde::{Deserialize, Serialize};

/// Maximum number of retained nodes accepted by Blood's `poraui_tree_push_node`.
pub const MAX_TREE_NODES: usize = 4096;

/// Stable 1-based node handle returned by [`WidgetTree`] builders.
/// `NodeId::ROOT` (`0`) addresses the top-level Blood page root.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct NodeId(pub u32);

impl NodeId {
    /// Virtual root parent ID (`0`) for top-level children.
    pub const ROOT: Self = Self(0);

    /// Raw 1-based wire ID passed to `poraui_tree_push_node`.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// Wire node kinds matching `bindings/blood/packages/surface_ffi/tree.blood` (`1..=51`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[repr(u32)]
pub enum NodeKind {
    /// Flex column container (`v.col`).
    Col = 1,
    /// Flex row container (`v.row`).
    Row = 2,
    /// Z-stack container (`v.stack`).
    Stack = 3,
    /// Canonical Blood `poraui.button`.
    Button = 4,
    /// Canonical Blood `poraui.select`.
    Select = 5,
    /// Option child of a [`Self::Select`], [`Self::Dropdown`], or [`Self::Tabs`] node.
    SelectOption = 6,
    /// Canonical Blood `poraui.bar_chart`.
    BarChart = 7,
    /// Data series child of a chart node.
    ChartSeries = 8,
    /// Canonical Blood `poraui.switch`.
    Switch = 9,
    /// Host-owned native child embed slot (`v.surface`), projected to [`crate::NativeSlotRect`].
    NativeSlot = 10,
    /// Canonical Blood `poraui.text` / `poraui.heading`.
    Text = 11,
    /// Canonical Blood `poraui.chip`.
    Chip = 12,
    /// Canonical Blood `poraui.kbd`.
    Kbd = 13,
    /// Canonical Blood `poraui.link`.
    Link = 14,
    /// Canonical Blood `poraui.toggle_button`.
    ToggleButton = 15,
    /// Canonical Blood `poraui.tabs`.
    Tabs = 16,
    /// Canonical Blood `poraui.disclosure`.
    Disclosure = 17,
    /// Canonical Blood `poraui.checkbox`.
    Checkbox = 18,
    /// Canonical Blood `poraui.input`.
    Input = 19,
    /// Canonical Blood `poraui.slider`.
    Slider = 20,
    /// Canonical Blood `poraui.progress_bar`.
    ProgressBar = 21,
    /// Canonical Blood `poraui.meter`.
    Meter = 22,
    /// Canonical Blood `poraui.card`.
    Card = 23,
    /// Canonical Blood `poraui.alert`.
    Alert = 24,
    /// Canonical Blood `poraui.avatar`.
    Avatar = 25,
    /// Canonical Blood `poraui.separator`.
    Separator = 26,
    /// Canonical Blood `poraui.spinner`.
    Spinner = 27,
    /// Canonical Blood `poraui.skeleton`.
    Skeleton = 28,
    /// Canonical Blood `poraui.code`.
    Code = 29,
    /// Canonical Blood `poraui.dropdown`.
    Dropdown = 30,
    /// Canonical Blood `poraui.modal`.
    Modal = 31,
    /// Canonical Blood `poraui.toast`.
    Toast = 32,
    /// Canonical Blood `poraui.line_chart`.
    LineChart = 33,
    /// Canonical Blood `poraui.area_chart`.
    AreaChart = 34,
    /// Canonical Blood `poraui.donut_chart`.
    DonutChart = 35,
    /// Canonical Blood `poraui.sparkline`.
    Sparkline = 36,
    /// Canonical Blood `poraui.color_swatch`.
    ColorSwatch = 37,
    /// Canonical Blood `poraui.color_swatch_picker`.
    ColorSwatchPicker = 38,
    /// Canonical Blood `poraui.color_area`.
    ColorArea = 39,
    /// Canonical Blood `poraui.color_slider`.
    ColorSlider = 40,
    /// Canonical Blood `poraui.color_field`.
    ColorField = 41,
    /// Canonical Blood `poraui.color_picker`.
    ColorPicker = 42,
    /// Canonical Blood `poraui.calendar`.
    Calendar = 43,
    /// Canonical Blood `poraui.range_calendar`.
    RangeCalendar = 44,
    /// Canonical Blood `poraui.date_field`.
    DateField = 45,
    /// Canonical Blood `poraui.time_field`.
    TimeField = 46,
    /// Canonical Blood `poraui.date_picker`.
    DatePicker = 47,
    /// Canonical Blood `poraui.date_range_picker`.
    DateRangePicker = 48,
    /// Canonical Blood `poraui.table`.
    Table = 49,
    /// Column definition child under [`Self::Table`].
    TableColumn = 50,
    /// Data row child under [`Self::Table`].
    TableRow = 51,
}

/// Cross-axis alignment matching Blood's `ui.Align`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum BoxAlign {
    /// Align children to the start edge.
    Start = 0,
    /// Center children along the cross axis.
    Center = 1,
    /// Align children to the end edge.
    End = 2,
    /// Align children on their text baseline.
    Baseline = 3,
}

/// Visual variant matching Blood's `poraui.core.Variant`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ButtonVariant {
    /// Primary accent button.
    Primary = 0,
    /// Secondary muted surface button.
    Secondary = 1,
    /// Tertiary subtle button.
    Tertiary = 2,
    /// Outlined button.
    Outline = 3,
    /// Transparent ghost button.
    Ghost = 4,
    /// Destructive danger button.
    Danger = 5,
    /// Soft tinted danger button.
    DangerSoft = 6,
}

/// Control density matching Blood's `poraui.core.Size`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ControlSize {
    /// Compact small control.
    Sm = 0,
    /// Standard medium control.
    Md = 1,
    /// Spacious large control.
    Lg = 2,
}

/// Semantic intent role matching Blood's `poraui.core.Color`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum SemanticColor {
    /// Neutral default tone.
    Default = 0,
    /// Primary accent tone.
    Accent = 1,
    /// Positive success tone.
    Success = 2,
    /// Cautionary warning tone.
    Warning = 3,
    /// Destructive danger tone.
    Danger = 4,
}

/// Layout orientation matching Blood's `poraui.core.Orientation`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Orientation {
    /// Horizontal axis.
    Horizontal = 0,
    /// Vertical axis.
    Vertical = 1,
}

/// Fill treatment matching Blood's `poraui.ChipVariant`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ChipVariant {
    /// Solid primary tint.
    Primary = 0,
    /// Secondary surface fill.
    Secondary = 1,
    /// Subtle tertiary fill.
    Tertiary = 2,
    /// Translucent soft fill.
    Soft = 3,
}

/// Card/container surface elevation matching Blood's `poraui.Surface`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum SurfaceLevel {
    /// Default elevated surface.
    Default = 0,
    /// Secondary recessed surface.
    Secondary = 1,
    /// Tertiary nested surface.
    Tertiary = 2,
    /// Transparent unbacked container.
    Transparent = 3,
}

/// Typography role for [`NodeKind::Text`] nodes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum TextRole {
    /// Standard body copy.
    Body = 0,
    /// Muted secondary copy.
    Muted = 1,
    /// Section heading (`H4`).
    Heading = 2,
}

/// Editable color channel matching Blood's `poraui.core.ColorChannel`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ColorChannel {
    /// Hue (`0..360`).
    Hue = 0,
    /// Saturation (`0..1`).
    Saturation = 1,
    /// Brightness (`0..1`).
    Brightness = 2,
    /// Lightness (`0..1`).
    Lightness = 3,
    /// Alpha / Opacity (`0..1`).
    Alpha = 4,
    /// Red (`0..255`).
    Red = 5,
    /// Green (`0..255`).
    Green = 6,
    /// Blue (`0..255`).
    Blue = 7,
}

/// Color coordinate model matching Blood's `poraui.core.ColorSpace`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ColorSpace {
    /// Hue / Saturation / Brightness.
    Hsb = 0,
    /// Hue / Saturation / Lightness.
    Hsl = 1,
    /// Encoded sRGB.
    Rgb = 2,
}

/// One serialized node in a [`WidgetTree`] ready for `poraui_tree_push_node`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TreeNodeSpec {
    /// Node kind discriminant.
    pub kind: NodeKind,
    /// Parent [`NodeId`] (`NodeId::ROOT` for top-level children).
    pub parent: NodeId,
    /// Kind-specific bitflags.
    pub flags: u32,
    /// Kind-specific auxiliary parameter A.
    pub aux_a: u32,
    /// Kind-specific auxiliary parameter B (typically host `action_id` or `slot_id`).
    pub aux_b: u32,
    /// Float slot 0 (gap, width, value, or series value 0).
    pub f0: f32,
    /// Float slot 1 (padding, height, row height, or series value 1).
    pub f1: f32,
    /// Float slot 2 (explicit width, anchor X, max, or series value 2).
    pub f2: f32,
    /// Float slot 3 (explicit height, anchor Y, step, or series value 3).
    pub f3: f32,
    /// UTF-8 label, key/label pair, or chart metadata string.
    pub text: String,
}

/// Retained widget tree built on the Rust host and committed into Blood via
/// `poraui_tree_begin` / `poraui_tree_push_node` / `poraui_tree_commit`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WidgetTree {
    nodes: Vec<TreeNodeSpec>,
}

/// Strip NUL delimiter bytes so compound wire payloads (`a\0b`) cannot be injected or truncated.
fn sanitize_field(s: &str) -> String {
    if s.contains('\0') {
        s.replace('\0', "")
    } else {
        s.to_owned()
    }
}

/// Strip NUL and replace TAB delimiters so chart category lists (`c1\tc2`) cannot split unexpectedly.
fn sanitize_category(s: &str) -> String {
    if s.contains(['\0', '\t']) {
        s.replace('\0', "").replace('\t', " ")
    } else {
        s.to_owned()
    }
}

impl WidgetTree {
    /// Create an empty retained widget tree.
    #[must_use]
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    /// Borrow all staged nodes in topological push order.
    #[must_use]
    pub fn nodes(&self) -> &[TreeNodeSpec] {
        &self.nodes
    }

    /// Number of nodes currently in the tree.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether the tree contains no nodes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        kind: NodeKind,
        parent: NodeId,
        flags: u32,
        aux_a: u32,
        aux_b: u32,
        f0: f32,
        f1: f32,
        f2: f32,
        f3: f32,
        text: impl Into<String>,
    ) -> NodeId {
        assert!(
            self.nodes.len() < MAX_TREE_NODES,
            "WidgetTree exceeds MAX_TREE_NODES ({MAX_TREE_NODES})"
        );
        assert!(
            (parent.0 as usize) <= self.nodes.len(),
            "parent NodeId({}) does not exist yet (tree has {} nodes)",
            parent.0,
            self.nodes.len()
        );
        self.nodes.push(TreeNodeSpec {
            kind,
            parent,
            flags,
            aux_a,
            aux_b,
            f0,
            f1,
            f2,
            f3,
            text: text.into(),
        });
        NodeId(self.nodes.len() as u32)
    }

    /// Append a vertical flex column (`v.col`).
    #[allow(clippy::too_many_arguments)]
    pub fn col(
        &mut self,
        parent: NodeId,
        gap: f32,
        pad: f32,
        align: BoxAlign,
        width: f32,
        height: f32,
        w_fill: bool,
        h_fill: bool,
    ) -> NodeId {
        let flags = u32::from(w_fill) | (u32::from(h_fill) << 1);
        self.push(
            NodeKind::Col,
            parent,
            flags,
            align as u32,
            0,
            gap,
            pad,
            width,
            height,
            "",
        )
    }

    /// Append a horizontal flex row (`v.row`).
    #[allow(clippy::too_many_arguments)]
    pub fn row(
        &mut self,
        parent: NodeId,
        gap: f32,
        pad: f32,
        align: BoxAlign,
        width: f32,
        height: f32,
        w_fill: bool,
        h_fill: bool,
    ) -> NodeId {
        let flags = u32::from(w_fill) | (u32::from(h_fill) << 1);
        self.push(
            NodeKind::Row,
            parent,
            flags,
            align as u32,
            0,
            gap,
            pad,
            width,
            height,
            "",
        )
    }

    /// Append an overlapping Z-stack (`v.stack`).
    pub fn stack(&mut self, parent: NodeId, w_fill: bool, h_fill: bool) -> NodeId {
        let flags = u32::from(w_fill) | (u32::from(h_fill) << 1);
        self.push(NodeKind::Stack, parent, flags, 0, 0, 0.0, 0.0, 0.0, 0.0, "")
    }

    /// Append a canonical Blood `poraui.button`.
    pub fn button(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: impl Into<String>,
        variant: ButtonVariant,
        size: ControlSize,
    ) -> NodeId {
        self.button_with_flags(parent, action_id, label, variant, size, false, false, false)
    }

    /// Append a canonical Blood `poraui.button` with explicit disabled/pending/full-width flags.
    #[allow(clippy::too_many_arguments)]
    pub fn button_with_flags(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: impl Into<String>,
        variant: ButtonVariant,
        size: ControlSize,
        disabled: bool,
        pending: bool,
        full_width: bool,
    ) -> NodeId {
        let flags = u32::from(disabled) | (u32::from(pending) << 1) | (u32::from(full_width) << 2);
        let aux_a = (variant as u32) | ((size as u32) << 8);
        self.push(
            NodeKind::Button,
            parent,
            flags,
            aux_a,
            action_id,
            0.0,
            0.0,
            0.0,
            0.0,
            label,
        )
    }

    /// Append a canonical Blood `poraui.chip`.
    pub fn chip(
        &mut self,
        parent: NodeId,
        label: impl Into<String>,
        color: SemanticColor,
        variant: ChipVariant,
        size: ControlSize,
        disabled: bool,
    ) -> NodeId {
        let aux_a = (color as u32) | ((variant as u32) << 8) | ((size as u32) << 16);
        self.push(
            NodeKind::Chip,
            parent,
            u32::from(disabled),
            aux_a,
            0,
            0.0,
            0.0,
            0.0,
            0.0,
            label,
        )
    }

    /// Append a canonical Blood `poraui.kbd`.
    pub fn kbd(&mut self, parent: NodeId, chord: impl Into<String>) -> NodeId {
        self.push(NodeKind::Kbd, parent, 0, 0, 0, 0.0, 0.0, 0.0, 0.0, chord)
    }

    /// Append a canonical Blood `poraui.link`.
    pub fn link(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: impl Into<String>,
        color: SemanticColor,
        disabled: bool,
    ) -> NodeId {
        self.push(
            NodeKind::Link,
            parent,
            u32::from(disabled),
            color as u32,
            action_id,
            0.0,
            0.0,
            0.0,
            0.0,
            label,
        )
    }

    /// Append a canonical Blood `poraui.toggle_button`.
    #[allow(clippy::too_many_arguments)]
    pub fn toggle_button(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: impl Into<String>,
        selected: bool,
        variant: ButtonVariant,
        size: ControlSize,
        disabled: bool,
        controlled: bool,
    ) -> NodeId {
        let flags = u32::from(selected) | (u32::from(disabled) << 1) | (u32::from(controlled) << 2);
        let aux_a = (variant as u32) | ((size as u32) << 8);
        self.push(
            NodeKind::ToggleButton,
            parent,
            flags,
            aux_a,
            action_id,
            0.0,
            0.0,
            0.0,
            0.0,
            label,
        )
    }

    /// Append a canonical Blood `poraui.tabs`. Push tab items via [`Self::select_option`].
    #[allow(clippy::too_many_arguments)]
    pub fn tabs(
        &mut self,
        parent: NodeId,
        action_id: u32,
        active: u32,
        orientation: Orientation,
        size: ControlSize,
        secondary: bool,
        disabled: bool,
        controlled: bool,
        item_width: f32,
    ) -> NodeId {
        let flags =
            u32::from(secondary) | (u32::from(disabled) << 1) | (u32::from(controlled) << 2);
        let aux_a = (active & 0xffff) | ((orientation as u32) << 16) | ((size as u32) << 24);
        self.push(
            NodeKind::Tabs,
            parent,
            flags,
            aux_a,
            action_id,
            item_width,
            0.0,
            0.0,
            0.0,
            "",
        )
    }

    /// Append a canonical Blood `poraui.disclosure`. Push expanded body children under the returned [`NodeId`].
    #[allow(clippy::too_many_arguments)]
    pub fn disclosure(
        &mut self,
        parent: NodeId,
        action_id: u32,
        title: impl Into<String>,
        expanded: bool,
        disabled: bool,
        plain: bool,
        controlled: bool,
        content_height: f32,
        trigger_height: f32,
        width: f32,
    ) -> NodeId {
        let flags = u32::from(expanded)
            | (u32::from(disabled) << 1)
            | (u32::from(plain) << 2)
            | (u32::from(controlled) << 3);
        self.push(
            NodeKind::Disclosure,
            parent,
            flags,
            0,
            action_id,
            content_height,
            trigger_height,
            width,
            0.0,
            title,
        )
    }

    /// Append a canonical Blood `poraui.select` trigger & menu container.
    /// Add options as children via [`Self::select_option`].
    pub fn select(
        &mut self,
        parent: NodeId,
        action_id: u32,
        placeholder: impl Into<String>,
        width: f32,
        row_height: f32,
        visible_rows: u32,
    ) -> NodeId {
        self.push(
            NodeKind::Select,
            parent,
            0,
            visible_rows,
            action_id,
            width,
            row_height,
            0.0,
            0.0,
            placeholder,
        )
    }

    /// Append a canonical Blood `poraui.select` with an explicit popup anchor position `(x, y)`.
    #[allow(clippy::too_many_arguments)]
    pub fn select_anchored(
        &mut self,
        parent: NodeId,
        action_id: u32,
        placeholder: impl Into<String>,
        width: f32,
        row_height: f32,
        visible_rows: u32,
        anchor_x: f32,
        anchor_y: f32,
    ) -> NodeId {
        self.push(
            NodeKind::Select,
            parent,
            1,
            visible_rows,
            action_id,
            width,
            row_height,
            anchor_x,
            anchor_y,
            placeholder,
        )
    }

    /// Append a canonical Blood `poraui.select` with optional anchor and controlled-selection flag.
    #[allow(clippy::too_many_arguments)]
    pub fn select_with_options(
        &mut self,
        parent: NodeId,
        action_id: u32,
        placeholder: impl Into<String>,
        width: f32,
        row_height: f32,
        visible_rows: u32,
        anchor: Option<(f32, f32)>,
        controlled: bool,
    ) -> NodeId {
        let (anchor_flag, ax, ay) = match anchor {
            Some((x, y)) => (1u32, x, y),
            None => (0u32, 0.0, 0.0),
        };
        let flags = anchor_flag | (u32::from(controlled) << 1);
        self.push(
            NodeKind::Select,
            parent,
            flags,
            visible_rows,
            action_id,
            width,
            row_height,
            ax,
            ay,
            placeholder,
        )
    }

    /// Append a canonical Blood `poraui.dropdown` action menu. Push items via [`Self::select_option`].
    #[allow(clippy::too_many_arguments)]
    pub fn dropdown(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: impl Into<String>,
        width: f32,
        row_height: f32,
        visible_rows: u32,
        anchor: Option<(f32, f32)>,
        controlled: bool,
    ) -> NodeId {
        let (anchor_flag, ax, ay) = match anchor {
            Some((x, y)) => (1u32, x, y),
            None => (0u32, 0.0, 0.0),
        };
        let flags = anchor_flag | (u32::from(controlled) << 1);
        self.push(
            NodeKind::Dropdown,
            parent,
            flags,
            visible_rows,
            action_id,
            width,
            row_height,
            ax,
            ay,
            label,
        )
    }

    /// Append an option child under a [`Self::select`], [`Self::dropdown`], or [`Self::tabs`] node.
    pub fn select_option(
        &mut self,
        parent_id: NodeId,
        key: &str,
        label: &str,
        selected: bool,
        disabled: bool,
    ) -> NodeId {
        let flags = u32::from(selected) | (u32::from(disabled) << 1);
        let safe_key = sanitize_field(key);
        let safe_label = sanitize_field(label);
        self.push(
            NodeKind::SelectOption,
            parent_id,
            flags,
            0,
            0,
            0.0,
            0.0,
            0.0,
            0.0,
            format!("{safe_key}\0{safe_label}"),
        )
    }

    /// Append a canonical Blood `poraui.bar_chart`. Add data series via [`Self::chart_series`].
    pub fn bar_chart(
        &mut self,
        parent: NodeId,
        action_id: u32,
        title: &str,
        categories: &[&str],
        width: f32,
        height: f32,
    ) -> NodeId {
        self.cartesian_chart(
            NodeKind::BarChart,
            parent,
            action_id,
            title,
            categories,
            width,
            height,
        )
    }

    /// Append a canonical Blood `poraui.line_chart`. Add data series via [`Self::chart_series`].
    pub fn line_chart(
        &mut self,
        parent: NodeId,
        action_id: u32,
        title: &str,
        categories: &[&str],
        width: f32,
        height: f32,
    ) -> NodeId {
        self.cartesian_chart(
            NodeKind::LineChart,
            parent,
            action_id,
            title,
            categories,
            width,
            height,
        )
    }

    /// Append a canonical Blood `poraui.area_chart`. Add data series via [`Self::chart_series`].
    pub fn area_chart(
        &mut self,
        parent: NodeId,
        action_id: u32,
        title: &str,
        categories: &[&str],
        width: f32,
        height: f32,
    ) -> NodeId {
        self.cartesian_chart(
            NodeKind::AreaChart,
            parent,
            action_id,
            title,
            categories,
            width,
            height,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn cartesian_chart(
        &mut self,
        kind: NodeKind,
        parent: NodeId,
        action_id: u32,
        title: &str,
        categories: &[&str],
        width: f32,
        height: f32,
    ) -> NodeId {
        let safe_title = sanitize_field(title);
        let encoded = if categories.is_empty() {
            format!("{safe_title}\0")
        } else {
            let safe_cats: Vec<String> = categories.iter().map(|c| sanitize_category(c)).collect();
            format!("{safe_title}\0{}", safe_cats.join("\t"))
        };
        self.push(
            kind, parent, 0, 0, action_id, width, height, 0.0, 0.0, encoded,
        )
    }

    /// Append a canonical Blood `poraui.donut_chart`. Add series via [`Self::chart_series`].
    #[allow(clippy::too_many_arguments)]
    pub fn donut_chart(
        &mut self,
        parent: NodeId,
        action_id: u32,
        title: &str,
        categories: &[&str],
        diameter: f32,
        thickness: f32,
        legend_width: f32,
        show_labels: bool,
        show_legend: bool,
    ) -> NodeId {
        let safe_title = sanitize_field(title);
        let encoded = if categories.is_empty() {
            format!("{safe_title}\0")
        } else {
            let safe_cats: Vec<String> = categories.iter().map(|c| sanitize_category(c)).collect();
            format!("{safe_title}\0{}", safe_cats.join("\t"))
        };
        let flags = u32::from(show_labels) | (u32::from(!show_legend) << 1);
        self.push(
            NodeKind::DonutChart,
            parent,
            flags,
            0,
            action_id,
            diameter,
            thickness,
            legend_width,
            0.0,
            encoded,
        )
    }

    /// Append a canonical Blood `poraui.sparkline`. Push one data series via [`Self::chart_series`].
    pub fn sparkline(
        &mut self,
        parent: NodeId,
        label: &str,
        width: f32,
        height: f32,
        stretch: bool,
        color: Option<SemanticColor>,
    ) -> NodeId {
        let aux_a = color.map_or(0xff, |c| c as u32);
        self.push(
            NodeKind::Sparkline,
            parent,
            u32::from(stretch),
            aux_a,
            0,
            width,
            height,
            0.0,
            0.0,
            label,
        )
    }

    /// Append a data series child under a chart node.
    ///
    /// At most 64 series per chart are accepted by Blood's `poraui.ChartData`.
    pub fn chart_series(&mut self, chart_id: NodeId, label: &str, values: &[f32]) -> NodeId {
        if values.len() <= 4 {
            let f0 = values.first().copied().unwrap_or(0.0);
            let f1 = values.get(1).copied().unwrap_or(0.0);
            let f2 = values.get(2).copied().unwrap_or(0.0);
            let f3 = values.get(3).copied().unwrap_or(0.0);
            self.push(
                NodeKind::ChartSeries,
                chart_id,
                1,
                values.len() as u32,
                0,
                f0,
                f1,
                f2,
                f3,
                label,
            )
        } else {
            let safe_label = sanitize_field(label);
            let csv = values
                .iter()
                .map(|v| {
                    if v.is_finite() {
                        format!("{v}")
                    } else {
                        "NaN".to_owned()
                    }
                })
                .collect::<Vec<_>>()
                .join(",");
            self.push(
                NodeKind::ChartSeries,
                chart_id,
                0,
                0,
                0,
                0.0,
                0.0,
                0.0,
                0.0,
                format!("{safe_label}\0{csv}"),
            )
        }
    }

    /// Append a canonical Blood `poraui.switch` (uncontrolled after initial commit).
    pub fn switch(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: impl Into<String>,
        checked: bool,
        disabled: bool,
    ) -> NodeId {
        self.switch_with_mode(parent, action_id, label, checked, disabled, false)
    }

    /// Append a canonical Blood `poraui.switch` whose checked state is synced on every commit.
    pub fn switch_controlled(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: impl Into<String>,
        checked: bool,
        disabled: bool,
    ) -> NodeId {
        self.switch_with_mode(parent, action_id, label, checked, disabled, true)
    }

    fn switch_with_mode(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: impl Into<String>,
        checked: bool,
        disabled: bool,
        controlled: bool,
    ) -> NodeId {
        let flags = u32::from(checked) | (u32::from(disabled) << 1) | (u32::from(controlled) << 2);
        self.push(
            NodeKind::Switch,
            parent,
            flags,
            0,
            action_id,
            0.0,
            0.0,
            0.0,
            0.0,
            label,
        )
    }

    /// Append a canonical Blood `poraui.checkbox`.
    #[allow(clippy::too_many_arguments)]
    pub fn checkbox(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: impl Into<String>,
        checked: bool,
        color: SemanticColor,
        size: ControlSize,
        disabled: bool,
        invalid: bool,
        controlled: bool,
    ) -> NodeId {
        let flags = u32::from(checked)
            | (u32::from(disabled) << 1)
            | (u32::from(controlled) << 2)
            | (u32::from(invalid) << 3);
        let aux_a = (color as u32) | ((size as u32) << 8);
        self.push(
            NodeKind::Checkbox,
            parent,
            flags,
            aux_a,
            action_id,
            0.0,
            0.0,
            0.0,
            0.0,
            label,
        )
    }

    /// Append a canonical Blood `poraui.input`.
    #[allow(clippy::too_many_arguments)]
    pub fn input(
        &mut self,
        parent: NodeId,
        action_id: u32,
        placeholder: &str,
        value: &str,
        size: ControlSize,
        width: f32,
        disabled: bool,
        invalid: bool,
        controlled: bool,
    ) -> NodeId {
        let flags = u32::from(disabled) | (u32::from(invalid) << 1) | (u32::from(controlled) << 2);
        let safe_placeholder = sanitize_field(placeholder);
        let safe_value = sanitize_field(value);
        self.push(
            NodeKind::Input,
            parent,
            flags,
            size as u32,
            action_id,
            width,
            0.0,
            0.0,
            0.0,
            format!("{safe_placeholder}\0{safe_value}"),
        )
    }

    /// Append a canonical Blood `poraui.slider`.
    #[allow(clippy::too_many_arguments)]
    pub fn slider(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: impl Into<String>,
        value: f32,
        min: f32,
        max: f32,
        step: f32,
        width: f32,
        controlled: bool,
    ) -> NodeId {
        let width_u32 = if width.is_finite() && width > 0.0 {
            width.round().clamp(1.0, 16_384.0) as u32
        } else {
            0
        };
        self.push(
            NodeKind::Slider,
            parent,
            u32::from(controlled),
            width_u32,
            action_id,
            value,
            min,
            max,
            step,
            label,
        )
    }

    /// Append a canonical Blood `poraui.progress_bar`.
    #[allow(clippy::too_many_arguments)]
    pub fn progress_bar(
        &mut self,
        parent: NodeId,
        label: impl Into<String>,
        value: Option<f32>,
        color: SemanticColor,
        width: f32,
        height: f32,
        show_value: bool,
        disabled: bool,
    ) -> NodeId {
        let (indet, v) = match value {
            Some(v) => (false, v),
            None => (true, 0.0),
        };
        let flags = u32::from(show_value) | (u32::from(disabled) << 1) | (u32::from(indet) << 2);
        self.push(
            NodeKind::ProgressBar,
            parent,
            flags,
            color as u32,
            0,
            v,
            width,
            height,
            0.0,
            label,
        )
    }

    /// Append a canonical Blood `poraui.meter`.
    #[allow(clippy::too_many_arguments)]
    pub fn meter(
        &mut self,
        parent: NodeId,
        label: impl Into<String>,
        value: f32,
        color: SemanticColor,
        width: f32,
        height: f32,
        show_value: bool,
        disabled: bool,
    ) -> NodeId {
        let flags = u32::from(show_value) | (u32::from(disabled) << 1);
        self.push(
            NodeKind::Meter,
            parent,
            flags,
            color as u32,
            0,
            value,
            width,
            height,
            0.0,
            label,
        )
    }

    /// Append a canonical Blood `poraui.card` container.
    #[allow(clippy::too_many_arguments)]
    pub fn card(
        &mut self,
        parent: NodeId,
        level: SurfaceLevel,
        gap: f32,
        padding: f32,
        width: f32,
        w_fill: bool,
        bordered: bool,
    ) -> NodeId {
        let flags = u32::from(bordered) | (u32::from(w_fill) << 1);
        self.push(
            NodeKind::Card,
            parent,
            flags,
            level as u32,
            0,
            gap,
            padding,
            width,
            0.0,
            "",
        )
    }

    /// Append a canonical Blood `poraui.alert`.
    pub fn alert(
        &mut self,
        parent: NodeId,
        title: &str,
        description: &str,
        color: SemanticColor,
        dismiss_action_id: Option<u32>,
    ) -> NodeId {
        let (flags, aid) = match dismiss_action_id {
            Some(id) => (1, id),
            None => (0, 0),
        };
        let safe_title = sanitize_field(title);
        let safe_desc = sanitize_field(description);
        self.push(
            NodeKind::Alert,
            parent,
            flags,
            color as u32,
            aid,
            0.0,
            0.0,
            0.0,
            0.0,
            format!("{safe_title}\0{safe_desc}"),
        )
    }

    /// Append a canonical Blood `poraui.avatar`.
    pub fn avatar(
        &mut self,
        parent: NodeId,
        name: impl Into<String>,
        color: SemanticColor,
        size: f32,
        ring: f32,
        soft: bool,
    ) -> NodeId {
        self.push(
            NodeKind::Avatar,
            parent,
            u32::from(soft),
            color as u32,
            0,
            size,
            ring,
            0.0,
            0.0,
            name,
        )
    }

    /// Append a canonical Blood `poraui.separator`.
    pub fn separator(&mut self, parent: NodeId, orientation: Orientation) -> NodeId {
        self.push(
            NodeKind::Separator,
            parent,
            0,
            orientation as u32,
            0,
            0.0,
            0.0,
            0.0,
            0.0,
            "",
        )
    }

    /// Append a canonical Blood `poraui.spinner`.
    pub fn spinner(
        &mut self,
        parent: NodeId,
        label: impl Into<String>,
        color: SemanticColor,
        size: f32,
    ) -> NodeId {
        self.push(
            NodeKind::Spinner,
            parent,
            0,
            color as u32,
            0,
            size,
            0.0,
            0.0,
            0.0,
            label,
        )
    }

    /// Append a canonical Blood `poraui.skeleton`.
    pub fn skeleton(&mut self, parent: NodeId, width: f32, height: f32) -> NodeId {
        self.push(
            NodeKind::Skeleton,
            parent,
            0,
            0,
            0,
            width,
            height,
            0.0,
            0.0,
            "",
        )
    }

    /// Append a canonical Blood `poraui.code`.
    pub fn code(&mut self, parent: NodeId, value: impl Into<String>) -> NodeId {
        self.push(NodeKind::Code, parent, 0, 0, 0, 0.0, 0.0, 0.0, 0.0, value)
    }

    /// Append a canonical Blood `poraui.modal` dialog container.
    #[allow(clippy::too_many_arguments)]
    pub fn modal(
        &mut self,
        parent: NodeId,
        action_id: u32,
        title: impl Into<String>,
        width: f32,
        padding: f32,
        gap: f32,
        close_button: bool,
        dismiss_outside: bool,
        blur_backdrop: bool,
    ) -> NodeId {
        let flags = u32::from(close_button)
            | (u32::from(dismiss_outside) << 1)
            | (u32::from(blur_backdrop) << 2);
        self.push(
            NodeKind::Modal,
            parent,
            flags,
            0,
            action_id,
            width,
            padding,
            gap,
            0.0,
            title,
        )
    }

    /// Append a canonical Blood `poraui.toast`.
    pub fn toast(
        &mut self,
        parent: NodeId,
        action_id: u32,
        title: &str,
        detail: &str,
        color: SemanticColor,
    ) -> NodeId {
        let safe_title = sanitize_field(title);
        let safe_detail = sanitize_field(detail);
        self.push(
            NodeKind::Toast,
            parent,
            0,
            color as u32,
            action_id,
            0.0,
            0.0,
            0.0,
            0.0,
            format!("{safe_title}\0{safe_detail}"),
        )
    }

    /// Append a canonical Blood `poraui.color_swatch`.
    pub fn color_swatch(&mut self, parent: NodeId, hex: impl Into<String>, size: f32) -> NodeId {
        self.push(
            NodeKind::ColorSwatch,
            parent,
            0,
            0,
            0,
            size,
            0.0,
            0.0,
            0.0,
            hex,
        )
    }

    /// Append a canonical Blood `poraui.color_swatch_picker`.
    pub fn color_swatch_picker(
        &mut self,
        parent: NodeId,
        action_id: u32,
        selected_hex: &str,
        palette_hex: &[&str],
        controlled: bool,
    ) -> NodeId {
        let safe_sel = sanitize_field(selected_hex);
        let safe_pal: Vec<String> = palette_hex.iter().map(|c| sanitize_category(c)).collect();
        self.push(
            NodeKind::ColorSwatchPicker,
            parent,
            u32::from(controlled),
            0,
            action_id,
            0.0,
            0.0,
            0.0,
            0.0,
            format!("{safe_sel}\0{}", safe_pal.join("\t")),
        )
    }

    /// Append a canonical Blood `poraui.color_area`.
    #[allow(clippy::too_many_arguments)]
    pub fn color_area(
        &mut self,
        parent: NodeId,
        action_id: u32,
        hex: impl Into<String>,
        width: f32,
        height: f32,
        disabled: bool,
        controlled: bool,
    ) -> NodeId {
        let flags = u32::from(disabled) | (u32::from(controlled) << 1);
        self.push(
            NodeKind::ColorArea,
            parent,
            flags,
            0,
            action_id,
            width,
            height,
            0.0,
            0.0,
            hex,
        )
    }

    /// Append a canonical Blood `poraui.color_slider`.
    #[allow(clippy::too_many_arguments)]
    pub fn color_slider(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: &str,
        hex: &str,
        channel: ColorChannel,
        space: ColorSpace,
        width: f32,
        show_label: bool,
        disabled: bool,
        controlled: bool,
    ) -> NodeId {
        let flags =
            u32::from(disabled) | (u32::from(show_label) << 1) | (u32::from(controlled) << 2);
        let aux_a = (channel as u32) | ((space as u32) << 8);
        let safe_label = sanitize_field(label);
        let safe_hex = sanitize_field(hex);
        self.push(
            NodeKind::ColorSlider,
            parent,
            flags,
            aux_a,
            action_id,
            width,
            0.0,
            0.0,
            0.0,
            format!("{safe_label}\0{safe_hex}"),
        )
    }

    /// Append a canonical Blood `poraui.color_field`.
    #[allow(clippy::too_many_arguments)]
    pub fn color_field(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: &str,
        hex: &str,
        size: ControlSize,
        width: f32,
        disabled: bool,
        invalid: bool,
        controlled: bool,
    ) -> NodeId {
        let flags = u32::from(disabled) | (u32::from(invalid) << 1) | (u32::from(controlled) << 2);
        let safe_label = sanitize_field(label);
        let safe_hex = sanitize_field(hex);
        self.push(
            NodeKind::ColorField,
            parent,
            flags,
            size as u32,
            action_id,
            width,
            0.0,
            0.0,
            0.0,
            format!("{safe_label}\0{safe_hex}"),
        )
    }

    /// Append a canonical Blood `poraui.color_picker`.
    #[allow(clippy::too_many_arguments)]
    pub fn color_picker(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: &str,
        hex: &str,
        side: f32,
        width: f32,
        size: ControlSize,
        show_alpha: bool,
        disabled: bool,
        controlled: bool,
        anchor: Option<(f32, f32)>,
    ) -> NodeId {
        let (aflag, ax, ay) = match anchor {
            Some((x, y)) => (1u32, x, y),
            None => (0u32, 0.0, 0.0),
        };
        let flags = aflag
            | (u32::from(show_alpha) << 1)
            | (u32::from(disabled) << 2)
            | (u32::from(controlled) << 3);
        let safe_label = sanitize_field(label);
        let safe_hex = sanitize_field(hex);
        self.push(
            NodeKind::ColorPicker,
            parent,
            flags,
            size as u32,
            action_id,
            side,
            width,
            ax,
            ay,
            format!("{safe_label}\0{safe_hex}"),
        )
    }

    /// Append a canonical Blood `poraui.calendar`.
    #[allow(clippy::too_many_arguments)]
    pub fn calendar(
        &mut self,
        parent: NodeId,
        action_id: u32,
        iso_date: impl Into<String>,
        cell: f32,
        disabled: bool,
        fixed_weeks: bool,
        controlled: bool,
    ) -> NodeId {
        let flags =
            u32::from(disabled) | (u32::from(fixed_weeks) << 1) | (u32::from(controlled) << 2);
        self.push(
            NodeKind::Calendar,
            parent,
            flags,
            0,
            action_id,
            cell,
            0.0,
            0.0,
            0.0,
            iso_date,
        )
    }

    /// Append a canonical Blood `poraui.range_calendar`.
    #[allow(clippy::too_many_arguments)]
    pub fn range_calendar(
        &mut self,
        parent: NodeId,
        action_id: u32,
        start_iso: &str,
        end_iso: &str,
        cell: f32,
        disabled: bool,
        fixed_weeks: bool,
        controlled: bool,
    ) -> NodeId {
        let flags =
            u32::from(disabled) | (u32::from(fixed_weeks) << 1) | (u32::from(controlled) << 2);
        let s = sanitize_field(start_iso);
        let e = sanitize_field(end_iso);
        self.push(
            NodeKind::RangeCalendar,
            parent,
            flags,
            0,
            action_id,
            cell,
            0.0,
            0.0,
            0.0,
            format!("{s}\0{e}"),
        )
    }

    /// Append a canonical Blood `poraui.date_field`.
    #[allow(clippy::too_many_arguments)]
    pub fn date_field(
        &mut self,
        parent: NodeId,
        action_id: u32,
        iso_date: impl Into<String>,
        size: ControlSize,
        width: f32,
        disabled: bool,
        invalid: bool,
        controlled: bool,
    ) -> NodeId {
        let flags = u32::from(disabled) | (u32::from(invalid) << 1) | (u32::from(controlled) << 2);
        self.push(
            NodeKind::DateField,
            parent,
            flags,
            size as u32,
            action_id,
            width,
            0.0,
            0.0,
            0.0,
            iso_date,
        )
    }

    /// Append a canonical Blood `poraui.time_field`.
    #[allow(clippy::too_many_arguments)]
    pub fn time_field(
        &mut self,
        parent: NodeId,
        action_id: u32,
        iso_time: impl Into<String>,
        size: ControlSize,
        width: f32,
        twelve_hour: bool,
        seconds: bool,
        disabled: bool,
        invalid: bool,
        controlled: bool,
    ) -> NodeId {
        let flags = u32::from(disabled)
            | (u32::from(invalid) << 1)
            | (u32::from(twelve_hour) << 2)
            | (u32::from(seconds) << 3)
            | (u32::from(controlled) << 4);
        self.push(
            NodeKind::TimeField,
            parent,
            flags,
            size as u32,
            action_id,
            width,
            0.0,
            0.0,
            0.0,
            iso_time,
        )
    }

    /// Append a canonical Blood `poraui.date_picker`.
    #[allow(clippy::too_many_arguments)]
    pub fn date_picker(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: &str,
        iso_date: &str,
        width: f32,
        cell: f32,
        size: ControlSize,
        disabled: bool,
        controlled: bool,
        anchor: Option<(f32, f32)>,
    ) -> NodeId {
        let (aflag, ax, ay) = match anchor {
            Some((x, y)) => (1u32, x, y),
            None => (0u32, 0.0, 0.0),
        };
        let flags = aflag | (u32::from(disabled) << 1) | (u32::from(controlled) << 2);
        let safe_label = sanitize_field(label);
        let safe_date = sanitize_field(iso_date);
        self.push(
            NodeKind::DatePicker,
            parent,
            flags,
            size as u32,
            action_id,
            width,
            cell,
            ax,
            ay,
            format!("{safe_label}\0{safe_date}"),
        )
    }

    /// Append a canonical Blood `poraui.date_range_picker`.
    #[allow(clippy::too_many_arguments)]
    pub fn date_range_picker(
        &mut self,
        parent: NodeId,
        action_id: u32,
        label: &str,
        start_iso: &str,
        end_iso: &str,
        width: f32,
        cell: f32,
        size: ControlSize,
        disabled: bool,
        controlled: bool,
        anchor: Option<(f32, f32)>,
    ) -> NodeId {
        let (aflag, ax, ay) = match anchor {
            Some((x, y)) => (1u32, x, y),
            None => (0u32, 0.0, 0.0),
        };
        let flags = aflag | (u32::from(disabled) << 1) | (u32::from(controlled) << 2);
        let safe_label = sanitize_field(label);
        let safe_start = sanitize_field(start_iso);
        let safe_end = sanitize_field(end_iso);
        self.push(
            NodeKind::DateRangePicker,
            parent,
            flags,
            size as u32,
            action_id,
            width,
            cell,
            ax,
            ay,
            format!("{safe_label}\0{safe_start}\0{safe_end}"),
        )
    }

    /// Append a canonical Blood `poraui.table`. Push columns via [`Self::table_column`] and rows via [`Self::table_row`].
    #[allow(clippy::too_many_arguments)]
    pub fn table(
        &mut self,
        parent: NodeId,
        action_id: u32,
        width: f32,
        row_height: f32,
        visible_rows: u32,
        checkmarks: bool,
        multi_select: bool,
        disabled: bool,
        controlled: bool,
    ) -> NodeId {
        let flags = u32::from(disabled)
            | (u32::from(checkmarks) << 1)
            | (u32::from(multi_select) << 2)
            | (u32::from(controlled) << 3);
        self.push(
            NodeKind::Table,
            parent,
            flags,
            visible_rows,
            action_id,
            width,
            row_height,
            0.0,
            0.0,
            "",
        )
    }

    /// Append a column header definition child under a [`Self::table`] node (`width = 0.0` fills available width).
    pub fn table_column(
        &mut self,
        table_id: NodeId,
        title: impl Into<String>,
        width: f32,
        sortable: bool,
    ) -> NodeId {
        self.push(
            NodeKind::TableColumn,
            table_id,
            u32::from(sortable),
            0,
            0,
            width,
            0.0,
            0.0,
            0.0,
            title,
        )
    }

    /// Append a data row child under a [`Self::table`] node.
    #[allow(clippy::too_many_arguments)]
    pub fn table_row(
        &mut self,
        table_id: NodeId,
        key: &str,
        cells: &[&str],
        selected: bool,
        disabled: bool,
        danger: bool,
        status: Option<SemanticColor>,
    ) -> NodeId {
        let flags = u32::from(selected) | (u32::from(disabled) << 1) | (u32::from(danger) << 2);
        let aux_a = status.map_or(0xff, |c| c as u32);
        let safe_key = sanitize_field(key);
        let safe_cells: Vec<String> = cells.iter().map(|c| sanitize_category(c)).collect();
        self.push(
            NodeKind::TableRow,
            table_id,
            flags,
            aux_a,
            0,
            0.0,
            0.0,
            0.0,
            0.0,
            format!("{safe_key}\0{}", safe_cells.join("\t")),
        )
    }

    /// Append a host-owned native child embed slot (`v.surface`), returning its laid-out
    /// clip rect via [`crate::Frame::slots`].
    pub fn native_slot(
        &mut self,
        parent: NodeId,
        slot_id: u32,
        width: f32,
        height: f32,
        w_fill: bool,
        h_fill: bool,
    ) -> NodeId {
        let flags = u32::from(w_fill) | (u32::from(h_fill) << 1);
        self.push(
            NodeKind::NativeSlot,
            parent,
            flags,
            0,
            slot_id,
            width,
            height,
            0.0,
            0.0,
            "",
        )
    }

    /// Append canonical Blood text (`poraui.text` / `poraui.heading`).
    pub fn text(&mut self, parent: NodeId, value: impl Into<String>, role: TextRole) -> NodeId {
        self.push(
            NodeKind::Text,
            parent,
            0,
            role as u32,
            0,
            0.0,
            0.0,
            0.0,
            0.0,
            value,
        )
    }

    /// Build a canonical dynamic dashboard composition combining `Button`, `Switch`,
    /// an overlay-anchored `Select` (`QUAD_OVERLAY`), `BarChart`, and a host-mounted
    /// `NativeSlot` (`slot_id = 77`).
    #[must_use]
    pub fn demo_dashboard(clicks: u32, selected_engine: &str) -> Self {
        let mut tree = Self::new();
        let stage = tree.stack(NodeId::ROOT, true, true);
        let root = tree.col(stage, 12.0, 16.0, BoxAlign::Start, 0.0, 0.0, true, false);
        tree.text(root, "Pora.UI Blood Surface", TextRole::Heading);

        let toolbar = tree.row(root, 10.0, 0.0, BoxAlign::Center, 0.0, 0.0, false, false);
        let btn_label = if clicks == 0 {
            "Run build".to_owned()
        } else {
            format!("Built ({clicks})")
        };
        tree.button(
            toolbar,
            101,
            btn_label,
            ButtonVariant::Primary,
            ControlSize::Md,
        );
        tree.button(
            toolbar,
            102,
            "Reset",
            ButtonVariant::Secondary,
            ControlSize::Md,
        );
        tree.switch(toolbar, 201, "Live reload", true, false);

        // Reserve 36 pt vertical band for the root-anchored overlay Select trigger at (16, 108).
        let _select_band = tree.row(root, 0.0, 0.0, BoxAlign::Start, 240.0, 36.0, false, false);

        let chart = tree.bar_chart(
            root,
            401,
            "Quarterly builds",
            &["Q1", "Q2", "Q3", "Q4"],
            560.0,
            190.0,
        );
        tree.chart_series(chart, "Orders", &[120.0, 185.0, 162.0, 240.0]);
        tree.chart_series(chart, "Returns", &[18.0, 24.0, 19.0, 29.0]);

        tree.native_slot(root, 77, 240.0, 64.0, false, false);

        // Overlay-anchored Select in the stage stack so its open popup uses `QUAD_OVERLAY`
        // and blocks clicks from falling through to the BarChart beneath it.
        let sel = tree.select_anchored(stage, 301, "Target engine", 240.0, 36.0, 3, 16.0, 108.0);
        tree.select_option(
            sel,
            "blood",
            "Blood (Canonical)",
            selected_engine == "blood",
            false,
        );
        tree.select_option(
            sel,
            "rune",
            "Rune Binding",
            selected_engine == "rune",
            false,
        );
        tree.select_option(
            sel,
            "gpui",
            "GPUI Binding",
            selected_engine == "gpui",
            false,
        );
        tree
    }

    /// Build a Phase 3 multi-family showcase purely using the generated typed Rust
    /// builders spanning Buttons, Forms, Display, Overlays, and Charts.
    #[must_use]
    pub fn demo_five_families() -> Self {
        use crate::generated::{
            AlertBuilder, AvatarBuilder, CardBuilder, CheckboxBuilder, ChipBuilder, CodeBuilder,
            DisclosureBuilder, DonutChartBuilder, InputBuilder, KbdBuilder, LineChartBuilder,
            LinkBuilder, MeterBuilder, ProgressBarBuilder, SeparatorBuilder, SkeletonBuilder,
            SliderBuilder, SparklineBuilder, SpinnerBuilder, TabsBuilder, TextBuilder,
            ToastBuilder, ToggleButtonBuilder,
        };

        let mut tree = Self::new();
        let root = tree.col(
            NodeId::ROOT,
            12.0,
            16.0,
            BoxAlign::Start,
            0.0,
            0.0,
            true,
            false,
        );

        // Display + Buttons header card
        let card = CardBuilder::new()
            .padding(14.0)
            .gap(10.0)
            .push(&mut tree, root);
        let header = tree.row(card, 10.0, 0.0, BoxAlign::Center, 0.0, 0.0, false, false);
        AvatarBuilder::new("Pora UI")
            .color(SemanticColor::Accent)
            .size(32.0)
            .push(&mut tree, header);
        TextBuilder::heading("Phase 3 Blood Component Families").push(&mut tree, header);
        ChipBuilder::new("Canonical")
            .color(SemanticColor::Success)
            .push(&mut tree, header);
        KbdBuilder::new("Cmd+K").push(&mut tree, header);
        CodeBuilder::new("ABI v3").push(&mut tree, header);

        SeparatorBuilder::horizontal().push(&mut tree, card);

        // Buttons family: Tabs + ToggleButton + Link + Disclosure
        TabsBuilder::new(501)
            .tab("overview", "Overview")
            .tab("metrics", "Metrics")
            .tab("alerts", "Alerts")
            .push(&mut tree, card);

        let btn_row = tree.row(card, 10.0, 0.0, BoxAlign::Center, 0.0, 0.0, false, false);
        ToggleButtonBuilder::new(502, "Pin panel")
            .selected(false)
            .push(&mut tree, btn_row);
        LinkBuilder::new(503, "Docs").push(&mut tree, btn_row);
        SpinnerBuilder::new("Syncing")
            .size(18.0)
            .push(&mut tree, btn_row);
        SkeletonBuilder::new(64.0, 16.0).push(&mut tree, btn_row);

        let disc = DisclosureBuilder::new(504, "Build diagnostics")
            .content_height(44.0)
            .push(&mut tree, card);
        TextBuilder::muted("Blood surface_ffi compiled with 0 lints.").push(&mut tree, disc);

        // Forms family: Checkbox + Input + Slider + ProgressBar + Meter
        let form_row = tree.row(root, 12.0, 0.0, BoxAlign::Center, 0.0, 0.0, false, false);
        CheckboxBuilder::new(601, "Enable cache")
            .checked(true)
            .push(&mut tree, form_row);
        InputBuilder::new(602, "Filter components")
            .width(200.0)
            .push(&mut tree, form_row);
        SliderBuilder::new(603, "Opacity")
            .value(75.0)
            .range(0.0, 100.0)
            .width(180.0)
            .push(&mut tree, form_row);

        let prog_row = tree.row(root, 16.0, 0.0, BoxAlign::Center, 0.0, 0.0, false, false);
        ProgressBarBuilder::new("Parity", Some(0.84))
            .size(220.0, 8.0)
            .push(&mut tree, prog_row);
        MeterBuilder::new("Memory", 0.35)
            .size(220.0, 8.0)
            .push(&mut tree, prog_row);

        // Display Alert + Overlays Toast
        AlertBuilder::new("Blood core active")
            .description("Single Blood source of truth rendering into Rune & GPUI.")
            .color(SemanticColor::Accent)
            .dismissible(701)
            .push(&mut tree, root);

        ToastBuilder::new(702, "Snapshot synced")
            .detail("All 5 component families ready")
            .color(SemanticColor::Success)
            .push(&mut tree, root);

        // Charts family: LineChart + DonutChart + Sparkline
        let charts_row = tree.row(root, 16.0, 0.0, BoxAlign::Start, 0.0, 0.0, false, false);
        LineChartBuilder::new(801, "Frame time")
            .categories(["Mon", "Tue", "Wed", "Thu"])
            .size(320.0, 160.0)
            .series("Blood", &[2.4, 2.2, 2.1, 2.0])
            .push(&mut tree, charts_row);
        DonutChartBuilder::new(802, "Share")
            .categories(["Blood", "Rune", "GPUI"])
            .diameter(130.0)
            .legend_width(150.0)
            .series("Engines", &[60.0, 20.0, 20.0])
            .push(&mut tree, charts_row);
        SparklineBuilder::new("FPS", &[58.0, 60.0, 60.0, 59.0, 60.0, 60.0])
            .size(110.0, 32.0)
            .push(&mut tree, charts_row);

        tree
    }

    /// Build a Phase 4 specialized showcase purely using the generated typed Rust
    /// builders spanning Colors, Dates, and Table.
    #[must_use]
    pub fn demo_specialized_families() -> Self {
        use crate::generated::{
            CalendarBuilder, ColorAreaBuilder, ColorFieldBuilder, ColorPickerBuilder,
            ColorSliderBuilder, ColorSwatchBuilder, ColorSwatchPickerBuilder, DateFieldBuilder,
            DatePickerBuilder, TableBuilder, TextBuilder, TimeFieldBuilder,
        };

        let mut tree = Self::new();
        let stage = tree.stack(NodeId::ROOT, true, true);
        let root = tree.col(stage, 12.0, 16.0, BoxAlign::Start, 0.0, 0.0, true, false);

        TextBuilder::heading("Phase 4 Colors, Dates & Table").push(&mut tree, root);

        // Colors row: Swatch + SwatchPicker + ColorArea + ColorSlider + ColorField
        let color_row = tree.row(root, 12.0, 0.0, BoxAlign::Center, 0.0, 0.0, false, false);
        ColorSwatchBuilder::new("#BE1835")
            .size(28.0)
            .push(&mut tree, color_row);
        ColorSwatchPickerBuilder::new(1001, "#BE1835")
            .palette(["#BE1835", "#2563EB", "#16A34A", "#D97706"])
            .push(&mut tree, color_row);
        ColorAreaBuilder::new(1002, "#BE1835")
            .size(140.0, 88.0)
            .push(&mut tree, color_row);
        let color_col = tree.col(color_row, 8.0, 0.0, BoxAlign::Start, 0.0, 0.0, false, false);
        ColorSliderBuilder::new(1003, "Hue", "#BE1835")
            .channel(ColorChannel::Hue)
            .width(180.0)
            .push(&mut tree, color_col);
        ColorFieldBuilder::new(1004, "Brand hex", "#BE1835")
            .width(180.0)
            .push(&mut tree, color_col);

        // Dates row: Calendar + DateField + TimeField
        let date_row = tree.row(root, 14.0, 0.0, BoxAlign::Start, 0.0, 0.0, false, false);
        CalendarBuilder::new(1101, "2026-12-28")
            .cell(28.0)
            .push(&mut tree, date_row);
        let fields_col = tree.col(date_row, 10.0, 0.0, BoxAlign::Start, 0.0, 0.0, false, false);
        DateFieldBuilder::new(1103, "2026-12-28")
            .width(160.0)
            .push(&mut tree, fields_col);
        TimeFieldBuilder::new(1104, "09:30")
            .width(140.0)
            .push(&mut tree, fields_col);

        // Table: sortable columns + selectable status rows
        TableBuilder::new(1201)
            .width(560.0)
            .row_height(36.0)
            .visible_rows(4)
            .column("Engine", 0.0, true)
            .column("Pipeline", 0.0, true)
            .column("Status", 120.0, false)
            .row(
                "blood",
                ["Blood", "Canonical", "Ready"],
                true,
                Some(SemanticColor::Success),
            )
            .row(
                "rune",
                ["Rune", "POD FFI", "Active"],
                false,
                Some(SemanticColor::Accent),
            )
            .row(
                "gpui",
                ["GPUI", "POD FFI", "Active"],
                false,
                Some(SemanticColor::Accent),
            )
            .push(&mut tree, root);

        // Root-anchored ColorPicker + DatePicker overlays
        ColorPickerBuilder::new(1005, "Accent", "#BE1835")
            .side(160.0)
            .width(150.0)
            .anchor(680.0, 56.0)
            .push(&mut tree, stage);
        DatePickerBuilder::new(1105, "Release", "2026-12-28")
            .width(210.0)
            .cell(28.0)
            .anchor(660.0, 170.0)
            .push(&mut tree, stage);

        tree
    }
}

/// Semantic action kind emitted by Blood's interactive components and drained by the host.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ActionKind {
    /// A `poraui.button` or `poraui.link` was activated via pointer click or keyboard Enter/Space.
    ButtonPress,
    /// A `poraui.select`, `poraui.dropdown`, or `poraui.table` row was activated (`payload` = item key, `value` = index).
    SelectChange,
    /// A chart category was hovered/inspected (`value` = category index, `-1` on leave).
    ChartInspect,
    /// A chart series or slice legend item was toggled (`value` = index, `payload` = series/slice label).
    ChartToggle,
    /// A `poraui.switch`, `poraui.checkbox`, or `poraui.toggle_button` was toggled (`value` = `1` or `0`).
    SwitchToggle,
    /// A `poraui.tabs` item was selected (`value` = tab index, `payload` = tab key).
    TabChange,
    /// A `poraui.disclosure` was expanded/collapsed (`value` = `1` if expanded else `0`).
    DisclosureToggle,
    /// A `poraui.input` text value changed (`payload` = updated text, `value` = byte length).
    TextChange,
    /// A `poraui.slider` value changed (`value` = milli-units `round(v * 1000)`, `payload` = formatted float).
    SliderChange,
    /// An `Alert`, `Modal`, or `Toast` dismiss control was activated.
    OverlayDismiss,
    /// A color control (`ColorSwatchPicker`, `ColorArea`, `ColorSlider`, `ColorField`, `ColorPicker`) changed (`value` = packed RGBA, `payload` = `#RRGGBB[AA]`).
    ColorChange,
    /// A calendar or date control changed (`value` = day ordinal, `payload` = `YYYY-MM-DD` or `YYYY-MM-DD..YYYY-MM-DD`).
    DateChange,
    /// A `TimeField` value changed (`value` = seconds since midnight, `payload` = `HH:MM[:SS]`).
    TimeChange,
    /// A `Table` sortable column header was activated (`value` = column index, `payload` = `"asc"` or `"desc"`).
    TableSort,
    /// Forward-compatible unknown wire code.
    Unknown(u32),
}

impl ActionKind {
    /// Decode a wire `u32` action kind from `poraui_surface_drain_actions`.
    #[must_use]
    pub const fn from_wire(code: u32) -> Self {
        match code {
            1 => Self::ButtonPress,
            2 => Self::SelectChange,
            3 => Self::ChartInspect,
            4 => Self::ChartToggle,
            5 => Self::SwitchToggle,
            6 => Self::TabChange,
            7 => Self::DisclosureToggle,
            8 => Self::TextChange,
            9 => Self::SliderChange,
            10 => Self::OverlayDismiss,
            11 => Self::ColorChange,
            12 => Self::DateChange,
            13 => Self::TimeChange,
            14 => Self::TableSort,
            other => Self::Unknown(other),
        }
    }
}

/// One drained semantic event produced by Blood's canonical component runtime.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ActionEvent {
    /// 1-based retained tree node ID (`0` for built-in Phase 1 static scenes).
    pub node_id: u32,
    /// Host-assigned `action_id` passed when pushing the widget node.
    pub action_id: u32,
    /// Semantic action category.
    pub kind: ActionKind,
    /// Signed integer payload (click count, item index, checked bit, milli-value, or `-1`).
    pub value: i32,
    /// Optional UTF-8 payload (e.g., selected option key, tab key, text value, or series label).
    pub payload: String,
}
