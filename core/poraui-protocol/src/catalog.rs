//! Canonical smoke trees covering all 82/82 Pora.UI catalog components (85 widgets total)
//! built via `blood-bindgen`-generated fluent builders in [`crate::widgets`].

use blood_bridge::{ContainerProps, NodeId, WidgetTree};

use crate::widgets::*;

/// One smoke specimen for a generated Pora.UI Mode B widget.
pub struct WidgetSpecimen {
    pub name: &'static str,
    pub family: &'static str,
    pub expects_overlay: bool,
    pub tree: WidgetTree,
}

fn sample_items() -> Vec<ItemSpec> {
    vec![
        ItemSpec {
            key: "alpha".to_owned(),
            label: "Alpha".to_owned(),
            detail: "Primary item".to_owned(),
            cells: vec!["Healthy".to_owned(), "18ms".to_owned()],
            ..ItemSpec::default()
        },
        ItemSpec {
            key: "beta".to_owned(),
            label: "Beta".to_owned(),
            detail: "Secondary item".to_owned(),
            cells: vec!["Active".to_owned(), "24ms".to_owned()],
            ..ItemSpec::default()
        },
        ItemSpec {
            key: "gamma".to_owned(),
            label: "Gamma".to_owned(),
            detail: "Tertiary item".to_owned(),
            cells: vec!["Idle".to_owned(), "31ms".to_owned()],
            ..ItemSpec::default()
        },
    ]
}

fn sample_columns() -> Vec<TableColumnSpec> {
    vec![
        TableColumnSpec {
            title: "Service".to_owned(),
            width: 140.0,
            sortable: true,
        },
        TableColumnSpec {
            title: "Status".to_owned(),
            width: 100.0,
            sortable: true,
        },
        TableColumnSpec {
            title: "Latency".to_owned(),
            width: 90.0,
            sortable: true,
        },
    ]
}

fn sample_categories() -> Vec<String> {
    vec!["Q1".into(), "Q2".into(), "Q3".into(), "Q4".into()]
}

fn sample_series() -> Vec<ChartSeriesSpec> {
    vec![ChartSeriesSpec {
        label: "Throughput".to_owned(),
        values: vec![24.0, 42.0, 35.0, 58.0],
        line: false,
        dashed: false,
    }]
}

fn sample_anchor() -> RectSpec {
    RectSpec {
        x: 40.0,
        y: 40.0,
        width: 120.0,
        height: 36.0,
    }
}

fn wrap_with_child(build_parent: impl FnOnce(&mut WidgetTree, NodeId) -> NodeId) -> WidgetTree {
    let mut t = WidgetTree::new();
    let p = build_parent(&mut t, NodeId::ROOT);
    let _ = TextBuilder::new("Nested child content").push(&mut t, p);
    t
}

/// Build one canonical Mode B `WidgetTree` for every single widget in [`WIDGET_CATALOG`]
/// (covering 100% — 82/82 catalog components plus `Text`, `Heading`, and `Code`).
#[must_use]
pub fn all_widget_specimens() -> Vec<WidgetSpecimen> {
    let items = sample_items();
    let cols = sample_columns();
    let cats = sample_categories();
    let series = sample_series();
    let anchor = sample_anchor();
    let crimson = ColorHsbSpec::default();
    let date = DateSpec {
        year: 2026,
        month: 12,
        day: 29,
    };
    let date_end = DateSpec {
        year: 2026,
        month: 12,
        day: 31,
    };

    let mut out = Vec::with_capacity(WIDGET_CATALOG.len());

    // --- Display (16) ---
    out.push(WidgetSpecimen {
        name: "Alert",
        family: "display",
        expects_overlay: false,
        tree: AlertBuilder::new("System notice")
            .description("All clusters healthy")
            .color(SemanticColor::Success)
            .dismissible(true)
            .action_id(10)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Avatar",
        family: "display",
        expects_overlay: false,
        tree: AvatarBuilder::new("Pora UI")
            .color(SemanticColor::Accent)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Card",
        family: "display",
        expects_overlay: false,
        tree: wrap_with_child(|t, r| CardBuilder::new().width(280.0).push(t, r)),
    });
    out.push(WidgetSpecimen {
        name: "EmptyState",
        family: "display",
        expects_overlay: false,
        tree: wrap_with_child(|t, r| {
            EmptyStateBuilder::new()
                .title("No results")
                .description("Adjust your filters")
                .width(280.0)
                .push(t, r)
        }),
    });
    out.push(WidgetSpecimen {
        name: "PoraIcon",
        family: "display",
        expects_overlay: false,
        tree: PoraIconBuilder::new("sparkles")
            .label("Sparkles")
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ProgressCircle",
        family: "display",
        expects_overlay: false,
        tree: ProgressCircleBuilder::new("Upload")
            .value(0.68)
            .show_value(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ScrollShadow",
        family: "display",
        expects_overlay: false,
        tree: wrap_with_child(|t, r| ScrollShadowBuilder::new().push(t, r)),
    });
    out.push(WidgetSpecimen {
        name: "Separator",
        family: "display",
        expects_overlay: false,
        tree: SeparatorBuilder::new().into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Skeleton",
        family: "display",
        expects_overlay: false,
        tree: SkeletonBuilder::new().width(180.0).height(24.0).into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Spinner",
        family: "display",
        expects_overlay: false,
        tree: SpinnerBuilder::new().label("Loading").into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Surface",
        family: "display",
        expects_overlay: false,
        tree: wrap_with_child(|t, r| {
            SurfaceBuilder::new()
                .level(SurfaceLevel::Secondary)
                .width(260.0)
                .push(t, r)
        }),
    });
    out.push(WidgetSpecimen {
        name: "Table",
        family: "display",
        expects_overlay: false,
        tree: TableBuilder::new(21)
            .columns(cols)
            .rows(items.clone())
            .width(360.0)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Typography",
        family: "display",
        expects_overlay: false,
        tree: TypographyBuilder::new()
            .title("Pora.UI")
            .body("Single Blood source of truth")
            .detail("Rune & GPUI parity")
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Text",
        family: "display",
        expects_overlay: false,
        tree: TextBuilder::new("Canonical text").into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Heading",
        family: "display",
        expects_overlay: false,
        tree: HeadingBuilder::new("Canonical heading")
            .level(HeadingLevel::H2)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Code",
        family: "display",
        expects_overlay: false,
        tree: CodeBuilder::new("blood build").into_tree(),
    });

    // --- Buttons (17) ---
    out.push(WidgetSpecimen {
        name: "Accordion",
        family: "buttons",
        expects_overlay: false,
        tree: AccordionBuilder::new(30)
            .items(items.clone())
            .expanded_keys(vec!["alpha".into()])
            .width(300.0)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Badge",
        family: "buttons",
        expects_overlay: false,
        tree: wrap_with_child(|t, r| BadgeBuilder::new("9+").push(t, r)),
    });
    out.push(WidgetSpecimen {
        name: "Breadcrumbs",
        family: "buttons",
        expects_overlay: false,
        tree: BreadcrumbsBuilder::new(32).items(items.clone()).into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Button",
        family: "buttons",
        expects_overlay: false,
        tree: ButtonBuilder::new(33, "Deploy")
            .variant(ButtonVariant::Primary)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ButtonGroup",
        family: "buttons",
        expects_overlay: false,
        tree: {
            let mut t = WidgetTree::new();
            let g = ButtonGroupBuilder::new().push(&mut t, NodeId::ROOT);
            let _ = ButtonBuilder::new(341, "Left").push(&mut t, g);
            let _ = ButtonBuilder::new(342, "Right").push(&mut t, g);
            t
        },
    });
    out.push(WidgetSpecimen {
        name: "Chip",
        family: "buttons",
        expects_overlay: false,
        tree: ChipBuilder::new("Active")
            .color(SemanticColor::Success)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "CloseButton",
        family: "buttons",
        expects_overlay: false,
        tree: CloseButtonBuilder::new(36).into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Disclosure",
        family: "buttons",
        expects_overlay: false,
        tree: wrap_with_child(|t, r| {
            DisclosureBuilder::new(37, "Advanced")
                .expanded(true)
                .width(260.0)
                .push(t, r)
        }),
    });
    out.push(WidgetSpecimen {
        name: "DisclosureGroup",
        family: "buttons",
        expects_overlay: false,
        tree: DisclosureGroupBuilder::new(38)
            .items(items.clone())
            .expanded_keys(vec!["alpha".into()])
            .width(280.0)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Kbd",
        family: "buttons",
        expects_overlay: false,
        tree: KbdBuilder::new("Ctrl+K").into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Link",
        family: "buttons",
        expects_overlay: false,
        tree: LinkBuilder::new(40, "Documentation").into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Pagination",
        family: "buttons",
        expects_overlay: false,
        tree: PaginationBuilder::new(41).page(2).total(7).into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Tabs",
        family: "buttons",
        expects_overlay: false,
        tree: TabsBuilder::new(42)
            .items(items.clone())
            .active(1)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "TagGroup",
        family: "buttons",
        expects_overlay: false,
        tree: TagGroupBuilder::new(43)
            .items(items.clone())
            .selected_keys(vec!["alpha".into()])
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ToggleButton",
        family: "buttons",
        expects_overlay: false,
        tree: ToggleButtonBuilder::new(44, "Bold")
            .selected(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ToggleButtonGroup",
        family: "buttons",
        expects_overlay: false,
        tree: ToggleButtonGroupBuilder::new(45)
            .items(items.clone())
            .selected_keys(vec!["alpha".into()])
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Toolbar",
        family: "buttons",
        expects_overlay: false,
        tree: {
            let mut t = WidgetTree::new();
            let tb = ToolbarBuilder::new()
                .name("Editor")
                .push(&mut t, NodeId::ROOT);
            let _ = ButtonBuilder::new(461, "Save").push(&mut t, tb);
            t
        },
    });

    // --- Forms (19) ---
    out.push(WidgetSpecimen {
        name: "Checkbox",
        family: "forms",
        expects_overlay: false,
        tree: CheckboxBuilder::new(50, "Accept terms")
            .checked(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "CheckboxGroup",
        family: "forms",
        expects_overlay: false,
        tree: CheckboxGroupBuilder::new(51)
            .items(items.clone())
            .selected_keys(vec!["alpha".into()])
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Field",
        family: "forms",
        expects_overlay: false,
        tree: {
            let mut t = WidgetTree::new();
            let f = FieldBuilder::new("Email")
                .required_mark(true)
                .push(&mut t, NodeId::ROOT);
            let _ = InputBuilder::new(521)
                .hint("you@example.com")
                .push(&mut t, f);
            t
        },
    });
    out.push(WidgetSpecimen {
        name: "Fieldset",
        family: "forms",
        expects_overlay: false,
        tree: wrap_with_child(|t, r| FieldsetBuilder::new("Profile").push(t, r)),
    });
    out.push(WidgetSpecimen {
        name: "Form",
        family: "forms",
        expects_overlay: false,
        tree: {
            let mut t = WidgetTree::new();
            let fm = FormBuilder::new(54)
                .name("Login")
                .push(&mut t, NodeId::ROOT);
            let _ = InputBuilder::new(541).hint("Username").push(&mut t, fm);
            t
        },
    });
    out.push(WidgetSpecimen {
        name: "Input",
        family: "forms",
        expects_overlay: false,
        tree: InputBuilder::new(55)
            .hint("Search...")
            .value("Pora.UI")
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "InputGroup",
        family: "forms",
        expects_overlay: false,
        tree: InputGroupBuilder::new(56)
            .prefix("https://")
            .suffix(".dev")
            .value("porabuild")
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "InputOtp",
        family: "forms",
        expects_overlay: false,
        tree: InputOtpBuilder::new(57).value("123").digits(6).into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Label",
        family: "forms",
        expects_overlay: false,
        tree: LabelBuilder::new("Workspace")
            .required_mark(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ListBox",
        family: "forms",
        expects_overlay: false,
        tree: ListBoxBuilder::new(59)
            .items(items.clone())
            .selected_keys(vec!["beta".into()])
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Meter",
        family: "forms",
        expects_overlay: false,
        tree: MeterBuilder::new("CPU").value(0.62).into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "NumberField",
        family: "forms",
        expects_overlay: false,
        tree: NumberFieldBuilder::new(61).value(42.0).into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ProgressBar",
        family: "forms",
        expects_overlay: false,
        tree: ProgressBarBuilder::new("Build")
            .value(Some(0.75))
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "RadioGroup",
        family: "forms",
        expects_overlay: false,
        tree: RadioGroupBuilder::new(63)
            .items(items.clone())
            .selected(1)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "SearchField",
        family: "forms",
        expects_overlay: false,
        tree: SearchFieldBuilder::new(64).value("blood").into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Slider",
        family: "forms",
        expects_overlay: false,
        tree: SliderBuilder::new(65, "Volume").value(64.0).into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Switch",
        family: "forms",
        expects_overlay: false,
        tree: SwitchBuilder::new(66, "Notifications")
            .checked(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "SwitchGroup",
        family: "forms",
        expects_overlay: false,
        tree: SwitchGroupBuilder::new(67)
            .label("Alerts")
            .items(items.clone())
            .selected_keys(vec!["alpha".into()])
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "TextArea",
        family: "forms",
        expects_overlay: false,
        tree: TextAreaBuilder::new(68)
            .name("Release notes")
            .value("Line 1\nLine 2")
            .into_tree(),
    });

    // --- Overlays (12) ---
    out.push(WidgetSpecimen {
        name: "AlertDialog",
        family: "overlays",
        expects_overlay: true,
        tree: AlertDialogBuilder::new(70, "Delete workspace?")
            .detail("This cannot be undone.")
            .open(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Autocomplete",
        family: "overlays",
        expects_overlay: true,
        tree: AutocompleteBuilder::new(71, "Command")
            .items(items.clone())
            .open(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ComboBox",
        family: "overlays",
        expects_overlay: true,
        tree: ComboBoxBuilder::new(72, "Framework")
            .items(items.clone())
            .open(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "CommandPalette",
        family: "overlays",
        expects_overlay: true,
        tree: CommandPaletteBuilder::new(73)
            .items(items.clone())
            .open(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Drawer",
        family: "overlays",
        expects_overlay: true,
        tree: wrap_with_child(|t, r| DrawerBuilder::new(74, "Inspector").open(true).push(t, r)),
    });
    out.push(WidgetSpecimen {
        name: "Dropdown",
        family: "overlays",
        expects_overlay: true,
        tree: DropdownBuilder::new(75, "Actions")
            .items(items.clone())
            .open(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "HoverCard",
        family: "overlays",
        expects_overlay: true,
        tree: wrap_with_child(|t, r| {
            HoverCardBuilder::new(76)
                .anchor(anchor.clone())
                .open(true)
                .push(t, r)
        }),
    });
    out.push(WidgetSpecimen {
        name: "Modal",
        family: "overlays",
        expects_overlay: true,
        tree: wrap_with_child(|t, r| ModalBuilder::new(77, "Settings").open(true).push(t, r)),
    });
    out.push(WidgetSpecimen {
        name: "Popover",
        family: "overlays",
        expects_overlay: true,
        tree: wrap_with_child(|t, r| {
            PopoverBuilder::new(78)
                .anchor(anchor.clone())
                .open(true)
                .push(t, r)
        }),
    });
    out.push(WidgetSpecimen {
        name: "Select",
        family: "overlays",
        expects_overlay: true,
        tree: SelectBuilder::new(79, "Region")
            .items(items)
            .selected_key(Some("alpha".into()))
            .open(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Toast",
        family: "overlays",
        expects_overlay: false,
        tree: ToastBuilder::new(80, "Saved")
            .detail("Changes synced")
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Tooltip",
        family: "overlays",
        expects_overlay: true,
        tree: TooltipBuilder::new(81, "Press Ctrl+K")
            .anchor(anchor)
            .open(true)
            .into_tree(),
    });

    // --- Colors (6) ---
    out.push(WidgetSpecimen {
        name: "ColorArea",
        family: "colors",
        expects_overlay: false,
        tree: ColorAreaBuilder::new(85).color(crimson.clone()).into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ColorField",
        family: "colors",
        expects_overlay: false,
        tree: ColorFieldBuilder::new(86)
            .color(crimson.clone())
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ColorPicker",
        family: "colors",
        expects_overlay: true,
        tree: ColorPickerBuilder::new(87)
            .color(crimson.clone())
            .open(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ColorSlider",
        family: "colors",
        expects_overlay: false,
        tree: ColorSliderBuilder::new(88)
            .color(crimson.clone())
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ColorSwatch",
        family: "colors",
        expects_overlay: false,
        tree: ColorSwatchBuilder::new().color(crimson.clone()).into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "ColorSwatchPicker",
        family: "colors",
        expects_overlay: false,
        tree: ColorSwatchPickerBuilder::new(90)
            .palette(vec![
                crimson.clone(),
                ColorHsbSpec {
                    hue: 210.0,
                    ..ColorHsbSpec::default()
                },
            ])
            .selected(crimson)
            .into_tree(),
    });

    // --- Dates (7) ---
    out.push(WidgetSpecimen {
        name: "Calendar",
        family: "dates",
        expects_overlay: false,
        tree: CalendarBuilder::new(95)
            .focused(date.clone())
            .selected(Some(date.clone()))
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "CalendarYearPicker",
        family: "dates",
        expects_overlay: false,
        tree: CalendarYearPickerBuilder::new(96)
            .focused_year(2026)
            .selected_year(Some(2026))
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "DateField",
        family: "dates",
        expects_overlay: false,
        tree: DateFieldBuilder::new(97).date(date.clone()).into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "DatePicker",
        family: "dates",
        expects_overlay: true,
        tree: DatePickerBuilder::new(98)
            .date(date.clone())
            .open(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "DateRangePicker",
        family: "dates",
        expects_overlay: true,
        tree: DateRangePickerBuilder::new(99)
            .start(date.clone())
            .end(date_end.clone())
            .open(true)
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "RangeCalendar",
        family: "dates",
        expects_overlay: false,
        tree: RangeCalendarBuilder::new(100)
            .start(date)
            .end(Some(date_end))
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "TimeField",
        family: "dates",
        expects_overlay: false,
        tree: TimeFieldBuilder::new(101)
            .hour(14)
            .minute(30)
            .seconds(true)
            .into_tree(),
    });

    // --- Charts (8) ---
    out.push(WidgetSpecimen {
        name: "LineChart",
        family: "charts",
        expects_overlay: false,
        tree: LineChartBuilder::new(105, "Line")
            .categories(cats.clone())
            .series(series.clone())
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "AreaChart",
        family: "charts",
        expects_overlay: false,
        tree: AreaChartBuilder::new(106, "Area")
            .categories(cats.clone())
            .series(series.clone())
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "BarChart",
        family: "charts",
        expects_overlay: false,
        tree: BarChartBuilder::new(107, "Bar")
            .categories(cats.clone())
            .series(series.clone())
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "PieChart",
        family: "charts",
        expects_overlay: false,
        tree: PieChartBuilder::new(108, "Pie")
            .categories(cats.clone())
            .series(series.clone())
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "DonutChart",
        family: "charts",
        expects_overlay: false,
        tree: DonutChartBuilder::new(109, "Donut")
            .categories(cats.clone())
            .series(series.clone())
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "RadarChart",
        family: "charts",
        expects_overlay: false,
        tree: RadarChartBuilder::new(110, "Radar")
            .categories(cats.clone())
            .series(series.clone())
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "RadialChart",
        family: "charts",
        expects_overlay: false,
        tree: RadialChartBuilder::new(111, "Radial")
            .categories(cats.clone())
            .series(series.clone())
            .into_tree(),
    });
    out.push(WidgetSpecimen {
        name: "Sparkline",
        family: "charts",
        expects_overlay: false,
        tree: SparklineBuilder::new("Latency")
            .categories(cats)
            .series(series)
            .into_tree(),
    });

    // Sanity helper ensuring container + native slot composition also compiles cleanly.
    let mut _check_layout = WidgetTree::new();
    let root = _check_layout.stack(NodeId::ROOT, ContainerProps::default());
    let _ = _check_layout.native_slot(root, 1, 120.0, 48.0);

    out
}

/// Build the rich canonical Wave 5 Mode B multi-component showcase tree shared
/// across Blood native, Rune, and GPUI for side-by-side visual parity & timing proof.
#[must_use]
pub fn wave5_showcase_tree() -> WidgetTree {
    let mut t = WidgetTree::new();
    let root = t.stack(
        NodeId::ROOT,
        ContainerProps {
            gap: 14.0,
            pad_x: 20.0,
            pad_y: 18.0,
            ..ContainerProps::default()
        },
    );

    // Header row: title + badges + action buttons
    let header = t.row(
        root,
        ContainerProps {
            gap: 10.0,
            align: 1,
            ..ContainerProps::default()
        },
    );
    let _ = HeadingBuilder::new("Pora.UI · Single Blood Core")
        .level(HeadingLevel::H2)
        .push(&mut t, header);
    let _ = BadgeBuilder::new("82 / 82")
        .color(SemanticColor::Accent)
        .push(&mut t, header);
    let _ = ChipBuilder::new("Mode B")
        .color(SemanticColor::Success)
        .push(&mut t, header);
    let _ = ButtonBuilder::new(201, "Deploy")
        .variant(ButtonVariant::Primary)
        .push(&mut t, header);
    let _ = ButtonBuilder::new(202, "Inspect")
        .variant(ButtonVariant::Secondary)
        .push(&mut t, header);

    // Middle two-column layout: controls on the left, live BarChart + Calendar on the right
    let cols = t.row(
        root,
        ContainerProps {
            gap: 16.0,
            ..ContainerProps::default()
        },
    );

    let left = t.stack(
        cols,
        ContainerProps {
            gap: 12.0,
            width: 310.0,
            ..ContainerProps::default()
        },
    );
    let _ = SwitchBuilder::new(204, "GPU Pixel Surface (Tier 1)")
        .checked(true)
        .push(&mut t, left);
    let _ = SliderBuilder::new(205, "Scale Quality")
        .value(84.0)
        .width(290.0)
        .push(&mut t, left);
    let _ = ProgressBarBuilder::new("Catalog Coverage")
        .value(Some(1.0))
        .width(290.0)
        .color(SemanticColor::Accent)
        .push(&mut t, left);
    let _ = ColorSwatchPickerBuilder::new(206)
        .palette(vec![
            ColorHsbSpec {
                hue: 350.0,
                saturation: 0.87,
                brightness: 0.75,
                alpha: 1.0,
            },
            ColorHsbSpec {
                hue: 234.0,
                saturation: 0.56,
                brightness: 0.85,
                alpha: 1.0,
            },
            ColorHsbSpec {
                hue: 152.0,
                saturation: 0.72,
                brightness: 0.68,
                alpha: 1.0,
            },
            ColorHsbSpec {
                hue: 36.0,
                saturation: 0.88,
                brightness: 0.90,
                alpha: 1.0,
            },
        ])
        .selected(ColorHsbSpec {
            hue: 350.0,
            saturation: 0.87,
            brightness: 0.75,
            alpha: 1.0,
        })
        .push(&mut t, left);
    let _ = SelectBuilder::new(203, "Target Engine")
        .items(vec![
            ItemSpec {
                key: "blood".into(),
                label: "Blood Native (D3D12 / Metal / Vulkan)".into(),
                ..ItemSpec::default()
            },
            ItemSpec {
                key: "rune".into(),
                label: "Rune (blood-bridge-rune)".into(),
                ..ItemSpec::default()
            },
            ItemSpec {
                key: "gpui".into(),
                label: "GPUI 0.3.0 (blood-bridge-gpui)".into(),
                ..ItemSpec::default()
            },
        ])
        .selected_key(Some("blood".into()))
        .width(290.0)
        .open(true)
        .push(&mut t, left);

    let right = t.stack(
        cols,
        ContainerProps {
            gap: 12.0,
            width: 370.0,
            ..ContainerProps::default()
        },
    );
    let _ = BarChartBuilder::new(207, "Frame Throughput (fps)")
        .categories(vec!["Blood".into(), "Rune".into(), "GPUI".into()])
        .series(vec![ChartSeriesSpec {
            label: "Tier 1 GPU".into(),
            values: vec![120.0, 120.0, 120.0],
            ..ChartSeriesSpec::default()
        }])
        .height(175.0)
        .push(&mut t, right);
    let _ = CalendarBuilder::new(208)
        .focused(DateSpec {
            year: 2026,
            month: 12,
            day: 29,
        })
        .selected(Some(DateSpec {
            year: 2026,
            month: 12,
            day: 29,
        }))
        .push(&mut t, right);

    t
}

/// One labeled visual QA page containing a clean non-overlapping grid of Pora.UI widgets.
pub struct QaPage {
    pub id: &'static str,
    pub title: &'static str,
    pub widget_names: Vec<&'static str>,
    pub tree: WidgetTree,
}

fn push_labeled_specimen(
    tree: &mut WidgetTree,
    col: NodeId,
    name: &'static str,
    specimen: &WidgetTree,
) {
    let cell = tree.stack(
        col,
        ContainerProps {
            gap: 4.0,
            ..ContainerProps::default()
        },
    );
    let _ = TextBuilder::new(name).muted(true).push(tree, cell);
    let _ = tree.append_subtree(cell, specimen);
}

fn build_column_page(
    id: &'static str,
    title: &'static str,
    columns: &[(&[&'static str], f32)],
    by_name: &std::collections::HashMap<&'static str, &WidgetSpecimen>,
) -> QaPage {
    let mut t = WidgetTree::new();
    let root = t.stack(
        NodeId::ROOT,
        ContainerProps {
            gap: 12.0,
            pad_x: 18.0,
            pad_y: 14.0,
            ..ContainerProps::default()
        },
    );
    let _ = HeadingBuilder::new(title)
        .level(HeadingLevel::H3)
        .push(&mut t, root);
    let row = t.row(
        root,
        ContainerProps {
            gap: 16.0,
            ..ContainerProps::default()
        },
    );
    let mut widget_names = Vec::new();
    for (names, width) in columns {
        let col = t.stack(
            row,
            ContainerProps {
                gap: 10.0,
                width: *width,
                ..ContainerProps::default()
            },
        );
        for &name in *names {
            let sp = by_name
                .get(name)
                .unwrap_or_else(|| panic!("missing widget specimen {name}"));
            push_labeled_specimen(&mut t, col, name, &sp.tree);
            widget_names.push(name);
        }
    }
    QaPage {
        id,
        title,
        widget_names,
        tree: t,
    }
}

/// Build visual QA pages covering 100% — all 85/85 widgets (82/82 Pora.UI catalog
/// components plus `Text`, `Heading`, `Code`) laid out cleanly for `1120x1040` windows.
#[must_use]
pub fn qa_catalog_pages() -> Vec<QaPage> {
    let specimens = all_widget_specimens();
    let by_name: std::collections::HashMap<&'static str, &WidgetSpecimen> =
        specimens.iter().map(|s| (s.name, s)).collect();

    let mut pages = vec![
        // Page 1: Display (16 widgets)
        build_column_page(
            "page1_display",
            "Pora.UI 82/82 QA · Page 1/8 · Display (16)",
            &[
                (
                    &[
                        "Alert",
                        "Avatar",
                        "Card",
                        "EmptyState",
                        "PoraIcon",
                        "ProgressCircle",
                    ],
                    332.0,
                ),
                (
                    &[
                        "ScrollShadow",
                        "Separator",
                        "Skeleton",
                        "Spinner",
                        "Surface",
                        "Typography",
                    ],
                    332.0,
                ),
                (&["Table", "Text", "Heading", "Code"], 384.0),
            ],
            &by_name,
        ),
        // Page 2: Buttons & Navigation (17 widgets)
        build_column_page(
            "page2_buttons",
            "Pora.UI 82/82 QA · Page 2/8 · Buttons & Navigation (17)",
            &[
                (
                    &[
                        "Accordion",
                        "Badge",
                        "Breadcrumbs",
                        "Button",
                        "ButtonGroup",
                        "Chip",
                    ],
                    344.0,
                ),
                (
                    &[
                        "CloseButton",
                        "Disclosure",
                        "DisclosureGroup",
                        "Kbd",
                        "Link",
                        "Pagination",
                    ],
                    344.0,
                ),
                (
                    &[
                        "Tabs",
                        "TagGroup",
                        "ToggleButton",
                        "ToggleButtonGroup",
                        "Toolbar",
                    ],
                    344.0,
                ),
            ],
            &by_name,
        ),
        // Page 3: Forms (19 widgets)
        build_column_page(
            "page3_forms",
            "Pora.UI 82/82 QA · Page 3/8 · Forms (19)",
            &[
                (
                    &[
                        "Checkbox",
                        "CheckboxGroup",
                        "Field",
                        "Fieldset",
                        "Form",
                        "Input",
                        "InputGroup",
                    ],
                    344.0,
                ),
                (
                    &[
                        "InputOtp",
                        "Label",
                        "ListBox",
                        "Meter",
                        "NumberField",
                        "ProgressBar",
                    ],
                    344.0,
                ),
                (
                    &[
                        "RadioGroup",
                        "SearchField",
                        "Slider",
                        "Switch",
                        "SwitchGroup",
                        "TextArea",
                    ],
                    344.0,
                ),
            ],
            &by_name,
        ),
        // Page 4: Colors (5 inline) + Dates (5 inline) + Toast (1) = 11 widgets
        build_column_page(
            "page4_colors_dates",
            "Pora.UI 82/82 QA · Page 4/8 · Colors, Dates & Toast (11)",
            &[
                (
                    &[
                        "ColorArea",
                        "ColorField",
                        "ColorSlider",
                        "ColorSwatch",
                        "ColorSwatchPicker",
                    ],
                    344.0,
                ),
                (&["Calendar", "CalendarYearPicker", "DateField"], 344.0),
                (&["RangeCalendar", "TimeField", "Toast"], 344.0),
            ],
            &by_name,
        ),
    ];

    // Page 5: Charts (8 widgets in a 3-column grid)
    let cats = sample_categories();
    let series = sample_series();
    {
        let mut t = WidgetTree::new();
        let root = t.stack(
            NodeId::ROOT,
            ContainerProps {
                gap: 12.0,
                pad_x: 18.0,
                pad_y: 14.0,
                ..ContainerProps::default()
            },
        );
        let _ = HeadingBuilder::new("Pora.UI 82/82 QA · Page 5/8 · Charts (8)")
            .level(HeadingLevel::H3)
            .push(&mut t, root);
        let r1 = t.row(
            root,
            ContainerProps {
                gap: 14.0,
                ..ContainerProps::default()
            },
        );
        let r2 = t.row(
            root,
            ContainerProps {
                gap: 14.0,
                ..ContainerProps::default()
            },
        );
        let r3 = t.row(
            root,
            ContainerProps {
                gap: 14.0,
                ..ContainerProps::default()
            },
        );
        let mut add_chart = |row: NodeId, label: &'static str, chart: WidgetTree| {
            let cell = t.stack(
                row,
                ContainerProps {
                    gap: 4.0,
                    width: 344.0,
                    ..ContainerProps::default()
                },
            );
            let _ = TextBuilder::new(label).muted(true).push(&mut t, cell);
            let _ = t.append_subtree(cell, &chart);
        };
        add_chart(
            r1,
            "LineChart",
            LineChartBuilder::new(105, "Line")
                .categories(cats.clone())
                .series(series.clone())
                .height(185.0)
                .into_tree(),
        );
        add_chart(
            r1,
            "AreaChart",
            AreaChartBuilder::new(106, "Area")
                .categories(cats.clone())
                .series(series.clone())
                .height(185.0)
                .into_tree(),
        );
        add_chart(
            r1,
            "BarChart",
            BarChartBuilder::new(107, "Bar")
                .categories(cats.clone())
                .series(series.clone())
                .height(185.0)
                .into_tree(),
        );
        add_chart(r2, "PieChart", by_name["PieChart"].tree.clone());
        add_chart(r2, "DonutChart", by_name["DonutChart"].tree.clone());
        add_chart(r2, "RadarChart", by_name["RadarChart"].tree.clone());
        add_chart(r3, "RadialChart", by_name["RadialChart"].tree.clone());
        add_chart(
            r3,
            "Sparkline",
            SparklineBuilder::new("Latency")
                .categories(cats)
                .series(series)
                .height(120.0)
                .into_tree(),
        );
        pages.push(QaPage {
            id: "page5_charts",
            title: "Pora.UI 82/82 QA · Page 5/8 · Charts (8)",
            widget_names: vec![
                "LineChart",
                "AreaChart",
                "BarChart",
                "PieChart",
                "DonutChart",
                "RadarChart",
                "RadialChart",
                "Sparkline",
            ],
            tree: t,
        });
    }

    // Page 6: Open Picker & Menu Overlays (6 widgets spaced in 2 non-overlapping rows)
    {
        let mut t = WidgetTree::new();
        let root = t.stack(
            NodeId::ROOT,
            ContainerProps {
                gap: 12.0,
                pad_x: 18.0,
                pad_y: 14.0,
                ..ContainerProps::default()
            },
        );
        let _ = HeadingBuilder::new("Pora.UI 82/82 QA · Page 6/8 · Picker & Menu Overlays (6)")
            .level(HeadingLevel::H3)
            .push(&mut t, root);
        let r1 = t.row(
            root,
            ContainerProps {
                gap: 16.0,
                height: 360.0,
                ..ContainerProps::default()
            },
        );
        for name in ["Select", "ComboBox", "Autocomplete"] {
            let col = t.stack(
                r1,
                ContainerProps {
                    gap: 4.0,
                    width: 344.0,
                    ..ContainerProps::default()
                },
            );
            push_labeled_specimen(&mut t, col, name, &by_name[name].tree);
        }
        let r2 = t.row(
            root,
            ContainerProps {
                gap: 16.0,
                height: 520.0,
                ..ContainerProps::default()
            },
        );
        for name in ["Dropdown", "ColorPicker", "DatePicker"] {
            let col = t.stack(
                r2,
                ContainerProps {
                    gap: 4.0,
                    width: 344.0,
                    ..ContainerProps::default()
                },
            );
            push_labeled_specimen(&mut t, col, name, &by_name[name].tree);
        }
        pages.push(QaPage {
            id: "page6_overlays_pickers",
            title: "Pora.UI 82/82 QA · Page 6/8 · Picker & Menu Overlays (6)",
            widget_names: vec![
                "Select",
                "ComboBox",
                "Autocomplete",
                "Dropdown",
                "ColorPicker",
                "DatePicker",
            ],
            tree: t,
        });
    }

    // Page 7: Anchored Overlays & DateRangePicker (4 widgets in distinct quadrants)
    {
        let mut t = WidgetTree::new();
        let root = t.stack(
            NodeId::ROOT,
            ContainerProps {
                gap: 12.0,
                pad_x: 18.0,
                pad_y: 14.0,
                ..ContainerProps::default()
            },
        );
        let _ = HeadingBuilder::new(
            "Pora.UI 82/82 QA · Page 7/8 · DateRangePicker, Popover, HoverCard & Tooltip (4)",
        )
        .level(HeadingLevel::H3)
        .push(&mut t, root);
        let top = t.stack(
            root,
            ContainerProps {
                gap: 4.0,
                width: 480.0,
                ..ContainerProps::default()
            },
        );
        push_labeled_specimen(
            &mut t,
            top,
            "DateRangePicker",
            &by_name["DateRangePicker"].tree,
        );

        let pop = PopoverBuilder::new(78)
            .anchor(RectSpec {
                x: 680.0,
                y: 90.0,
                width: 140.0,
                height: 36.0,
            })
            .open(true)
            .push(&mut t, NodeId::ROOT);
        let _ = TextBuilder::new("Popover content anchored top-right").push(&mut t, pop);

        let hc = HoverCardBuilder::new(76)
            .anchor(RectSpec {
                x: 140.0,
                y: 560.0,
                width: 140.0,
                height: 36.0,
            })
            .open(true)
            .push(&mut t, NodeId::ROOT);
        let _ = TextBuilder::new("HoverCard anchored bottom-left").push(&mut t, hc);

        let _ = TooltipBuilder::new(81, "Tooltip · Press Ctrl+K")
            .anchor(RectSpec {
                x: 680.0,
                y: 560.0,
                width: 140.0,
                height: 36.0,
            })
            .open(true)
            .push(&mut t, NodeId::ROOT);

        pages.push(QaPage {
            id: "page7_overlays_anchored",
            title: "Pora.UI 82/82 QA · Page 7/8 · Anchored Overlays (4)",
            widget_names: vec!["DateRangePicker", "Popover", "HoverCard", "Tooltip"],
            tree: t,
        });
    }

    // Page 8a-8d: Full-backdrop overlays (Modal, AlertDialog, Drawer, CommandPalette)
    for (id, name, title) in [
        (
            "page8a_modal",
            "Modal",
            "Pora.UI 82/82 QA · Page 8a · Modal",
        ),
        (
            "page8b_alert_dialog",
            "AlertDialog",
            "Pora.UI 82/82 QA · Page 8b · AlertDialog",
        ),
        (
            "page8c_drawer",
            "Drawer",
            "Pora.UI 82/82 QA · Page 8c · Drawer",
        ),
        (
            "page8d_command_palette",
            "CommandPalette",
            "Pora.UI 82/82 QA · Page 8d · CommandPalette",
        ),
    ] {
        let mut t = WidgetTree::new();
        let bg = t.stack(
            NodeId::ROOT,
            ContainerProps {
                gap: 12.0,
                pad_x: 24.0,
                pad_y: 20.0,
                ..ContainerProps::default()
            },
        );
        let _ = HeadingBuilder::new(title)
            .level(HeadingLevel::H3)
            .push(&mut t, bg);
        let _ = TextBuilder::new("Underlying page content behind full-viewport overlay backdrop")
            .muted(true)
            .push(&mut t, bg);
        let _ = ButtonBuilder::new(990, "Underlying Action")
            .variant(ButtonVariant::Secondary)
            .push(&mut t, bg);
        let _ = t.append_subtree(NodeId::ROOT, &by_name[name].tree);
        pages.push(QaPage {
            id,
            title,
            widget_names: vec![name],
            tree: t,
        });
    }

    pages
}

/// Interactive Mode B QA tree exercising click, toggle, typing/clipboard, slider drag,
/// select overlay, wheel scroll, native slot embedding, and modal input blocking.
#[must_use]
pub fn interactive_qa_tree(clicks: u32, flag_on: bool, modal_open: bool) -> WidgetTree {
    let mut t = WidgetTree::new();
    let root = t.stack(
        NodeId::ROOT,
        ContainerProps {
            gap: 14.0,
            pad_x: 24.0,
            pad_y: 20.0,
            ..ContainerProps::default()
        },
    );
    let hdr = t.row(
        root,
        ContainerProps {
            gap: 12.0,
            align: 1,
            ..ContainerProps::default()
        },
    );
    let _ = HeadingBuilder::new("Pora.UI Interactive Desktop QA")
        .level(HeadingLevel::H2)
        .push(&mut t, hdr);
    let _ = ChipBuilder::new(format!("Clicks: {clicks}"))
        .color(SemanticColor::Accent)
        .push(&mut t, hdr);
    let _ = ButtonBuilder::new(1001, "Increment")
        .variant(ButtonVariant::Primary)
        .push(&mut t, hdr);
    let _ = ButtonBuilder::new(1006, "Open Modal")
        .variant(ButtonVariant::Secondary)
        .push(&mut t, hdr);

    let controls = t.row(
        root,
        ContainerProps {
            gap: 16.0,
            align: 1,
            ..ContainerProps::default()
        },
    );
    let _ = InputBuilder::new(1003)
        .hint("Type or paste here...")
        .width(260.0)
        .push(&mut t, controls);
    let _ = SelectBuilder::new(1005, "Environment")
        .items(vec![
            ItemSpec {
                key: "dev".into(),
                label: "Development".into(),
                ..ItemSpec::default()
            },
            ItemSpec {
                key: "staging".into(),
                label: "Staging".into(),
                ..ItemSpec::default()
            },
            ItemSpec {
                key: "prod".into(),
                label: "Production".into(),
                ..ItemSpec::default()
            },
        ])
        .selected_key(Some("dev".into()))
        .width(200.0)
        .push(&mut t, controls);
    let _ = SwitchBuilder::new(1002, "Auto-sync")
        .checked(flag_on)
        .push(&mut t, controls);

    let _ = SliderBuilder::new(1004, "Opacity")
        .value(35.0)
        .width(320.0)
        .push(&mut t, root);

    let bottom = t.row(
        root,
        ContainerProps {
            gap: 18.0,
            ..ContainerProps::default()
        },
    );
    let scroll = t.scroll(
        bottom,
        blood_bridge::ScrollProps {
            width: 340.0,
            height: 180.0,
            gap: 8.0,
            pad: 12.0,
        },
    );
    for i in 0..14 {
        let _ =
            TextBuilder::new(format!("Scrollable log line #{i:02} · Pora.UI")).push(&mut t, scroll);
    }

    let slot_card = CardBuilder::new().width(280.0).push(&mut t, bottom);
    let _ = TextBuilder::new("Host NativeSlot #1")
        .muted(true)
        .push(&mut t, slot_card);
    let _ = t.native_slot(slot_card, 1, 240.0, 140.0);

    if modal_open {
        let modal = ModalBuilder::new(1007, "QA Modal Dialog")
            .open(true)
            .push(&mut t, NodeId::ROOT);
        let _ = TextBuilder::new("Press Escape or click Close to dismiss.").push(&mut t, modal);
        let _ = ButtonBuilder::new(1008, "Close")
            .variant(ButtonVariant::Primary)
            .push(&mut t, modal);
    }

    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qa_catalog_pages_cover_all_85_widgets() {
        let pages = qa_catalog_pages();
        let mut seen = std::collections::BTreeSet::new();
        for p in &pages {
            for &name in &p.widget_names {
                assert!(seen.insert(name), "duplicate widget in QA pages: {name}");
            }
        }
        let expected: std::collections::BTreeSet<&str> =
            WIDGET_CATALOG.iter().map(|w| w.name).collect();
        assert_eq!(seen, expected, "QA pages must cover 100% of WIDGET_CATALOG");
    }
}
