//! Retained dynamic widget-tree builder and semantic action types for Phase 2
//! of Pora.UI's single-Blood-source-of-truth architecture.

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

/// Wire node kinds matching `bindings/blood/packages/surface_ffi/tree.blood`.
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
    /// Option child of a [`Self::Select`] node.
    SelectOption = 6,
    /// Canonical Blood `poraui.bar_chart`.
    BarChart = 7,
    /// Data series child of a [`Self::BarChart`] node.
    ChartSeries = 8,
    /// Canonical Blood `poraui.switch`.
    Switch = 9,
    /// Host-owned native child embed slot (`v.surface`), projected to [`crate::NativeSlotRect`].
    NativeSlot = 10,
    /// Canonical Blood `poraui.text` / `poraui.heading`.
    Text = 11,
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
    /// Float slot 0 (gap, width, or series value 0).
    pub f0: f32,
    /// Float slot 1 (padding, height, row height, or series value 1).
    pub f1: f32,
    /// Float slot 2 (explicit width, anchor X, or series value 2).
    pub f2: f32,
    /// Float slot 3 (explicit height, anchor Y, or series value 3).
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

    /// Append an option child under a [`Self::select`] node.
    pub fn select_option(
        &mut self,
        select_id: NodeId,
        key: &str,
        label: &str,
        selected: bool,
        disabled: bool,
    ) -> NodeId {
        let flags = u32::from(selected) | (u32::from(disabled) << 1);
        self.push(
            NodeKind::SelectOption,
            select_id,
            flags,
            0,
            0,
            0.0,
            0.0,
            0.0,
            0.0,
            format!("{key}\0{label}"),
        )
    }

    /// Append a canonical Blood `poraui.bar_chart`.
    /// Add data series as children via [`Self::chart_series`].
    pub fn bar_chart(
        &mut self,
        parent: NodeId,
        action_id: u32,
        title: &str,
        categories: &[&str],
        width: f32,
        height: f32,
    ) -> NodeId {
        let encoded = if categories.is_empty() {
            title.to_owned()
        } else {
            format!("{title}\0{}", categories.join("\t"))
        };
        self.push(
            NodeKind::BarChart,
            parent,
            0,
            0,
            action_id,
            width,
            height,
            0.0,
            0.0,
            encoded,
        )
    }

    /// Append a data series child under a [`Self::bar_chart`] node.
    ///
    /// At most 64 series per chart are accepted by Blood's `poraui.ChartData`.
    pub fn chart_series(&mut self, chart_id: NodeId, label: &str, values: &[f32]) -> NodeId {
        if values.len() <= 4 {
            let f0 = values.first().copied().unwrap_or(0.0);
            let f1 = values.get(1).copied().unwrap_or(0.0);
            let f2 = values.get(2).copied().unwrap_or(0.0);
            let f3 = values.get(3).copied().unwrap_or(0.0);
            // Bit 0 (`flags = 1`) selects inline `f0..f3` so empty `&[]` yields 0 values.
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
                format!("{label}\0{csv}"),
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

    /// Append a canonical Blood `poraui.switch` whose checked state is forcefully synced on every commit.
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
}

/// Semantic action kind emitted by Blood's interactive components and drained by the host.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ActionKind {
    /// A `poraui.button` was activated via pointer click or keyboard Enter/Space.
    ButtonPress,
    /// A `poraui.select` option was activated (`payload` = selected item key, `value` = index).
    SelectChange,
    /// A `poraui.bar_chart` category was hovered/inspected (`value` = category index, `-1` on leave).
    ChartInspect,
    /// A `poraui.bar_chart` series legend item was toggled (`value` = series index, `payload` = series label).
    ChartToggle,
    /// A `poraui.switch` was toggled (`value` = `1` if checked else `0`).
    SwitchToggle,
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
    /// Signed integer payload (click count, item index, checked bit, or `-1`).
    pub value: i32,
    /// Optional UTF-8 payload (e.g., selected option key or toggled series label).
    pub payload: String,
}
