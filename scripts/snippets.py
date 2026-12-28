"""Small, stateful Blood apps shared by the website, agent reference and compiler gate."""

from textwrap import indent

ITEMS = '[hero.Item { key: "photos", label: "Photos", detail: "Your library" }, hero.Item { key: "music", label: "Music", detail: "Your playlists" }]'
DATE = "hero.core.DateValue.new(2026, 9, 5) ?? hero.core.DateValue.epoch()"
END = "hero.core.DateValue.new(2026, 9, 12) ?? hero.core.DateValue.epoch()"
COLOR = "hero.core.PickerColor.from_linear(hero.theme.Preset.accent(.BloodRed, true))"
TEXT = 'hero.text(mut v, "copy", "Changes are saved locally.", t, hero.Text { muted: true })'
BUTTON = 'hero.button(mut v, "save", "Save", t, hero.Button { icon: .Some(.Check) }, Msg.Act)'
ACTION = 'hero.button(mut v, "action", "Continue", t, hero.Button {}, Msg.Act)'
INPUT = 'hero.input(mut v, "name", "Name", s.value, t, hero.Input {}) { move value => .Changed(move value) }'
SIMPLE = {
    "alert": 'hero.alert(mut v, "saved", t, hero.Alert { title: "Changes saved", color: .Success }, .None)',
    "avatar": 'hero.avatar(mut v, "owner", "Ada Lovelace", t, hero.Avatar { color: .Accent })',
    "chip": 'hero.chip(mut v, "status", "Ready", t, hero.Chip { color: .Success })',
    "empty_state": 'hero.empty_state(mut v, "empty", t, hero.EmptyState { title: "No results", description: "Try adjusting your filters.", icon: .Some(.Inbox) }) { mut v =>\n    '
    + ACTION
    + "\n}",
    "hero_icon": 'hero.hero_icon(mut v, "rocket", .Rocket, 24.0, t.accent, "Launch")',
    "progress_circle": 'hero.progress_circle(mut v, "progress", "Upload", 0.72, t, hero.ProgressCircle { show_value: true })',
    "skeleton": 'hero.skeleton(mut v, "placeholder", t, 208.0, 18.0)',
    "spinner": 'hero.spinner(mut v, "activity", "Loading projects", t, .Accent, 28.0)',
    "surface": 'hero.surface(mut v, "panel", t, .Secondary, ui.Box { pad: ui.Insets.all(16.0) }) { mut v =>\n    '
    + TEXT
    + "\n}",
    "separator": 'hero.separator(mut v, "line", .Horizontal, t)',
    "typography": 'hero.typography(mut v, "intro", t, hero.Typography { title: "Project", detail: "Configuration", expression: "hero.theme.Theme.dark()" })',
    "scroll_shadow": """hero.scroll_shadow(mut v, "feed", t, ui.Size { w: 240.0, h: 160.0 }, 24.0) { mut v =>
    let style = v.style(ui.Style { color: .Some(hero.ink(t.foreground)), text_trim: .Cap })
    for i in 1..=12 { v.text_box("$i", "Activity $i", .Fill, .Fixed(32.0), style) }
}""",
    "badge": """hero.badge(mut v, "inbox", "3", t, .Danger) { mut v =>
    hero.avatar(mut v, "person", "Grace Hopper", t, hero.Avatar {})
}""",
    "kbd": 'hero.kbd(mut v, "keys", "Ctrl K", t)',
    "label": """hero.label(mut v, "label", "Work email", true, t)
hero.description(mut v, "hint", "Use your team account.", t)
hero.field_error(mut v, "error", "Enter a valid email address.", t)""",
    "meter": 'hero.meter(mut v, "quota", "Storage", 0.64, t, hero.Progress { color: .Success })',
    "progress_bar": 'hero.progress_bar(mut v, "build", "Build", .Some(0.64), t, hero.Progress {})',
    "color_swatch": f'hero.color_swatch(mut v, "accent", {COLOR}, 36.0, t)',
}
BOOL = {
    "button": 'hero.button(mut v, "save", if s.on { "Saved" } else { "Save" }, t, hero.Button { icon: .Some(.Check) }, Msg.Act)',
    "card": """hero.card(mut v, "project", t, hero.Card {}) { mut v =>
    hero.card_header(mut v) { mut v =>
        hero.card_title(mut v, "Project settings", t)
        hero.card_description(mut v, "Configure your workspace.", t)
    }
    hero.card_content(mut v) { mut v =>
        hero.switch(mut v, "live", "Live updates", s.on, t, hero.Choice {}, Msg.Act)
    }
    hero.card_footer(mut v) { mut v =>
        hero.button(mut v, "save", "Toggle", t, hero.Button {}, Msg.Act)
    }
}""",
    "button_group": """hero.button_group(mut v, "actions", .Horizontal) { mut v =>
    hero.button(mut v, "run", if s.on { "Stop" } else { "Run" }, t, hero.Button { edge: .First }, Msg.Act)
    hero.button(mut v, "more", "Toggle run", t, hero.Button { edge: .Last, icon: .Some(.Repeat), icon_only: true }, Msg.Act)
}""",
    "toggle_button": 'hero.toggle_button(mut v, "bold", "Bold", s.on, t, hero.Button {}, Msg.Act)',
    "close_button": """if !s.on { hero.close_button(mut v, "close", "Dismiss message", t, Msg.Act) }
else { hero.button(mut v, "restore", "Restore", t, hero.Button {}, Msg.Act) }""",
    "link": 'hero.link(mut v, "details", if s.on { "Hide details" } else { "Show details" }, .Accent, false, t, Msg.Act)\nif s.on { '
    + TEXT
    + " }",
    "toolbar": """hero.toolbar(mut v, "options", "Formatting commands", t) { mut v =>
    hero.toggle_button(mut v, "bold", "Bold", s.on, t, hero.Button {}, Msg.Act)
    hero.kbd(mut v, "key", "B", t)
}""",
    "checkbox": 'hero.checkbox(mut v, "terms", "Accept terms", s.on, t, hero.Choice {}, Msg.Act)',
    "switch": 'hero.switch(mut v, "lights", "Studio lights", s.on, t, hero.Choice { color: .Success }, Msg.Act)',
    "disclosure": """hero.disclosure(mut v, "details", "Details", s.on, t, hero.Disclosure {}, Msg.Act) { mut v =>
    """
    + TEXT
    + """
}""",
}
FIELDS = {
    "input": INPUT,
    "field": 'hero.field(mut v, "profile", "Full name", true, t) { mut v =>\n    '
    + INPUT
    + "\n}",
    "fieldset": 'hero.fieldset(mut v, "profile", "Profile", t) { mut v =>\n    '
    + INPUT
    + "\n}",
    "input_group": """let parts = hero.Affixes { prefix: "https://", suffix: ".example.com" }
hero.input_group(mut v, "address", "Workspace", s.value, parts, t, hero.Input {}) { move value => .Changed(move value) }""",
    "input_otp": 'hero.input_otp(mut v, "otp", s.value, 6, t, hero.Input {}) { move value => .Changed(move value) }',
    "search_field": 'hero.search_field(mut v, "query", "Search", s.value, t, hero.Input {}) { move value => .Changed(move value) }',
}
PANELS = {
    "modal": """hero.modal(mut v, "layer", "Create project", t, hero.Panel {}, Msg.Close) { mut v =>
    hero.button(mut v, "cancel", "Cancel", t, hero.Button { variant: .Secondary }, Msg.Close)
}""",
    "alert_dialog": """let alert = hero.AlertDialog { title: "Discard changes?", detail: "Local edits will be lost.", confirm: "Discard" }
hero.alert_dialog(mut v, "layer", t, alert, Msg.Close, Msg.Accept)""",
    "drawer": """hero.drawer(mut v, "layer", "Settings", .Right, t, hero.Panel {}, Msg.Close) { mut v =>
    hero.button(mut v, "done", "Done", t, hero.Button {}, Msg.Close)
}""",
    "popover": """hero.popover(mut v, "layer", t, placement, Msg.Close) { mut v =>
    hero.card_title(mut v, "Quick note", t)
}""",
    "hover_card": """hero.hover_card(mut v, "layer", t, placement, Msg.Close) { mut v =>
    hero.card_title(mut v, "Ada Lovelace", t)
}""",
    "tooltip": 'hero.tooltip(mut v, "layer", "Search the workspace", t, placement, Msg.Close)',
    "toast": 'hero.toast(mut v, hero.Toast { key: "saved", title: "Changes saved" }, t, Msg.Close)',
}


def app(
    name, body, fields="", msg="Act", update="let _ = msg", *, stack=False, init=""
):
    if "??" in fields:
        # Blood requires closed constants or pure calls in default initializers.
        # The checked date constructor returns Option, so resolve it in main.
        actual = []
        for line in fields.splitlines():
            if "??" in line:
                key, value = line.split(" = ", 1)
                init = key.split(":")[0] + ": " + value
                actual.append(key)
            else:
                actual.append(line)
        fields = "\n".join(actual)
    model = "    theme: hero.theme.Theme"
    if fields:
        model += "\n" + indent(fields, "    ")
    if stack:
        view = (
            'v.stack("root", ui.Box { h: .Fill, style: v.style(ui.Style { bg: .Some(hero.ink(t.background)) }) }) { mut v =>\n'
            + indent(body, "    ")
            + "\n}"
        )
    else:
        view = (
            'hero.page(mut v, "page", t) { mut v =>\n    v.col("sample", ui.Box { w: .Fixed(360.0), gap: 12.0, align: .Center }) { mut v =>\n'
            + indent(body, "        ")
            + "\n    }\n}"
        )
    argv = (
        "Model { theme: hero.theme.Theme.skin(.Dark, .BloodRed)"
        + (", " + init if init else "")
        + " }"
    )
    handler = "mut s" if "s." in update else "mut _s"
    commands = "mut cmds" if "cmds" in update else "mut _cmds"
    owns = (
        "str",
        "FieldChange",
        "SegmentEvent",
        "DateEvent",
        "ColorEvent",
        "NumberEvent",
        "hero.PickerEvent",
    )
    derive = "" if any(token in msg for token in owns) else "@derive(Copy)\n"
    return f"""namespace sample_{name}

{derive}priv enum Msg {{ {msg} }}
priv struct Model {{
{model}
}}

priv fn draw(s: Model, mut v: ui.View<Msg>) {{
    let t = s.theme
{indent(view, "    ")}
}}

priv fn on({handler}: Model, move msg: Msg, {commands}: ui.Cmds<Msg>) {{
{indent(update, "    ")}
}}

/// Open this example.
pub fn main() -> u8 {{
    provide {{ ui.WindowHost }} {{
        let model = {argv}
        ui.app.run("BloodHeroUI", 560.0, 480.0, move model, draw, on)
    }}
}}"""


def chart_data(categories, *rows):
    """Model setup for a chart. Blood field defaults cannot build one."""
    names = ", ".join(f'"{c}"' for c in categories.split())
    series = "".join(
        f'\n                hero.ChartSeries {{ label: "{label}", values: [{", ".join(values.split())}] }}'
        for label, values in rows
    )
    return (
        f"data: hero.ChartData.new(\n            [{names}]\n            [{series}\n            ]\n"
        "            .Decimal\n        )"
    )


def example(name):
    if name in SIMPLE:
        return app(name, SIMPLE[name])
    if name in BOOL:
        return app(
            name,
            BOOL[name],
            "on: bool = false",
            "Act",
            "match msg { .Act => s.on = !s.on }",
        )
    if name in FIELDS:
        return app(
            name,
            FIELDS[name],
            'value: str = ""',
            "Changed { value: str }",
            "match move msg { .Changed(value) => s.value = move value }",
        )
    if name == "form":
        return app(
            name,
            """hero.form(mut v, "profile", "Profile", t, Msg.Submit) { mut v =>
    """
            + INPUT
            + """
    if s.invalid { hero.field_error(mut v, "error", "Name is required.", t) }
}""",
            'value: str = ""\ninvalid: bool = false',
            "Changed { value: str }, Submit",
            """match move msg {
    .Changed(value) => { s.value = move value
        s.invalid = false }
    .Submit => s.invalid = s.value.trim().is_empty()
}""",
        )
    if name == "text_area":
        return app(
            name,
            'hero.text_area(mut v, "notes", "Notes", s.notes, 120.0, t, hero.Input {}) { move change => .Write(move change) }',
            'notes: hero.TextAreaState = hero.TextAreaState.new("")',
            "Write { change: ui.FieldChange }",
            "match msg { .Write(change) => { let _ = s.notes.apply(change) } }",
        )
    if name == "number_field":
        return app(
            name,
            'hero.number_field(mut v, "count", "Quantity", s.number, t, hero.Input {}) { move e => .Number(move e) }',
            "number: hero.NumberFieldState = hero.NumberFieldState { value: 3.0, max: 10.0 }",
            "Number { event: hero.NumberEvent }",
            "match msg { .Number(e) => s.number.apply(e) }",
        )
    if name in ("accordion", "checkbox_group", "switch_group", "tag_group"):
        extra = (
            ", hero.Disclosure {}"
            if name == "accordion"
            else ", hero.Choice {}"
            if name == "checkbox_group"
            else ", hero.SwitchGroup {}"
            if name == "switch_group"
            else ""
        )
        return app(
            name,
            f'hero.{name}(mut v, "options", s.items.view_of(), s.selected, t{extra}) {{ i => .Pick(i) }}',
            "items: Vec<hero.Item> = "
            + ITEMS
            + "\nselected: hero.core.SelectedKeys = hero.core.SelectedKeys.new()",
            "Pick { index: u64 }",
            "match msg { .Pick(i) => { let _ = s.selected.activate(s.items[i].key, .Multiple, .Toggle, false) } }",
        )
    if name == "toggle_button_group":
        return app(
            name,
            'hero.toggle_button_group(mut v, "format", s.items.view_of(), s.selected, t, hero.ToggleButtonGroup {}) { e => .Toggle(e) }',
            "items: Vec<hero.Item> = "
            + ITEMS
            + "\nselected: hero.core.SelectedKeys = hero.core.SelectedKeys.new()",
            "Toggle { event: hero.ToggleGroupEvent }",
            "let group = hero.ToggleButtonGroup {}\nmatch msg { .Toggle(e) => { let _ = group.apply(s.items.view_of(), mut s.selected, e, mut cmds) } }",
        )
    if name == "disclosure_group":
        return app(
            name,
            'hero.disclosure_group(mut v, "options", s.items.view_of(), s.expanded, t, hero.DisclosureGroup {}) { e => .Toggle(e) }',
            "items: Vec<hero.Item> = "
            + ITEMS
            + "\nexpanded: hero.core.SelectedKeys = hero.core.SelectedKeys.new()",
            "Toggle { event: hero.DisclosureGroupEvent }",
            "let group = hero.DisclosureGroup {}\nmatch msg { .Toggle(e) => { let _ = group.apply(s.items.view_of(), mut s.expanded, e, mut cmds) } }",
        )
    if name == "calendar_year_picker":
        return app(
            name,
            'hero.calendar_year_picker(mut v, "years", s.years, .Some(s.selected), t, hero.CalendarYearPicker { current_year: .Some(2026) }) { e => .Year(e) }',
            "years: hero.core.YearPickerState = hero.core.YearPickerState { open: true, focused: 2026 }\nselected: i32 = 2026",
            "Year { event: hero.YearPickerEvent }",
            """match msg {
    .Year(e) => {
        if hero.year_picker_change(mut s.years, e, mut cmds) is .Some(year) { s.selected = year }
    }
}""",
        )
    if name in ("tabs", "radio_group"):
        spec = "hero.Tabs {}" if name == "tabs" else "hero.Choice {}"
        return app(
            name,
            f'hero.{name}(mut v, "options", s.items.view_of(), s.active, t, {spec}) {{ nav => .Pick(nav) }}',
            "items: Vec<hero.Item> = " + ITEMS + "\nactive: u64 = 0",
            "Pick { nav: hero.Navigation }",
            "match msg { .Pick(nav) => s.active = nav.focus(mut cmds) }",
        )
    if name in ("pagination", "breadcrumbs"):
        call = (
            'hero.pagination(mut v, "pages", s.index, 12, t) { i => .Page(i) }'
            if name == "pagination"
            else """hero.breadcrumbs(mut v, "trail", s.items.view_of(), t) { i => .Page(i) }
hero.text(mut v, "page", s.items[s.index].label, t, hero.Text {})"""
        )
        setup = "" if name == "pagination" else "\nitems: Vec<hero.Item> = " + ITEMS
        return app(
            name,
            call,
            "index: u64 = 1" + setup,
            "Page { index: u64 }",
            "match msg { .Page(i) => s.index = i }",
        )
    if name in ("table", "list_box"):
        cols = ", s.columns.view_of()" if name == "table" else ""
        fields = "data: hero.Collection = hero.Collection.new(" + ITEMS + ", .Single)"
        if name == "table":
            fields += '\ncolumns: Vec<hero.TableColumn> = [hero.TableColumn { title: "Collection" }]'
        return app(
            name,
            f'hero.{name}(mut v, "rows", s.data{cols}, t, hero.ListBox {{}}) {{ e => .List(e) }}',
            fields,
            "List { event: hero.ListEvent }",
            "match msg { .List(e) => { let _ = s.data.apply(e, mut cmds) } }",
        )
    if name == "slider":
        return app(
            name,
            'hero.slider(mut v, "level", "Volume", s.level, t, hero.Slider {}) { x => .Set(x) }',
            "level: f32 = 64.0",
            "Set { value: f32 }",
            "match msg { .Set(x) => s.level = x }",
        )
    if name == "sparkline":
        return app(
            name,
            'hero.sparkline(mut v, "trend", "Requests per hour", s.data, t, hero.Sparkline {})',
            "data: hero.ChartData",
            init=chart_data("9 10 11 12 13 14", ("Requests", "18.0 24.0 21.0 32.0 30.0 41.0")),
        )
    if name in ("line_chart", "area_chart", "bar_chart", "pie_chart", "donut_chart", "radar_chart", "radial_chart"):
        # The model keeps the data and what the reader inspects. One event drives both.
        spec = {
            "line_chart": "hero.Chart {}",
            "area_chart": "hero.Chart { stack: .Sum }",
            "bar_chart": "hero.Chart {}",
            "radar_chart": "hero.Radar {}",
            "radial_chart": "hero.Radial {}",
        }.get(name, "hero.Pie {}")
        data = (
            chart_data("Desktop Mobile Tablet", ("Sessions", "58.0 34.0 8.0"))
            if name in ("pie_chart", "donut_chart", "radial_chart")
            else chart_data(
                "Mon Tue Wed Thu Fri",
                ("Direct", "42.0 51.0 47.0 63.0 70.0"),
                ("Search", "28.0 33.0 41.0 38.0 52.0"),
            )
        )
        return app(
            name,
            f'hero.{name}(mut v, "visits", "Visits", s.data, s.chart, t, {spec}) {{ event => .Chart(event) }}',
            "data: hero.ChartData\nchart: hero.ChartState = hero.ChartState.new()",
            "Chart { event: hero.ChartEvent }",
            "match msg { .Chart(event) => s.chart.apply(event) }",
            init=data,
        )
    if name in ("select", "dropdown", "autocomplete", "combo_box", "command_palette"):
        fields = "picker: hero.PickerState = hero.PickerState.new(" + ITEMS + ")"
        msg = "Menu { event: hero.PickerEvent }"
        change = "match msg { .Menu(e) => { let _ = s.picker.apply(e, mut cmds) } }"
        if name == "command_palette":
            call = """let trigger = v.scope_id().child("open").child("action")
let first = hero.command_query_id(v.scope_id().child("palette"))
hero.button(mut v, "open", "Search", t, hero.Button {}, Msg.Menu(.Open { trigger, first }))
hero.command_palette(mut v, "palette", s.picker, t, hero.Picker { width: 400.0 }) { move e => .Menu(move e) }"""
        else:
            call = (
                """let spec = hero.Picker { anchor: .Some(ui.Rect.new(60.0, 40.0, 256.0, 36.0)) }
hero."""
                + name
                + '(mut v, "picker", "Library", s.picker, t, spec) { move e => .Menu(move e) }'
            )
        return app(name, call, fields, msg, change, stack=True)
    if name in PANELS:
        anchor = name in ("popover", "tooltip", "hover_card")
        opener = """let trigger = v.scope_id().child("open").child("action")
hero.button(mut v, "open", "Open", t, hero.Button {}, Msg.Open(trigger))"""
        if name in ("hover_card", "tooltip"):
            opener = """let trigger = v.scope_id().child("open").child("action")
hero.button_with_target(mut v, "open", "Details", t, hero.Button {}, Msg.Open(trigger)) { mut v =>
    hero.hover_target(mut v, s.layer.open) { event => match event {
        .Enter(_) => .Open(trigger)
        .Leave => .Close
    } }
}"""
        if anchor:
            opener += "\nlet placement = hero.Popover { anchor: ui.Rect.new(0.0, 0.0, 96.0, 36.0) }"
        msg = "Open { trigger: ui.Id }, Close"
        accept = ""
        if name == "alert_dialog":
            msg += ", Accept"
            accept = "\n    .Accept => s.layer.dismiss(mut cmds)"
        body = opener + "\nif s.layer.open {\n" + indent(PANELS[name], "    ") + "\n}"
        return app(
            name,
            body,
            "layer: hero.OverlayState = hero.OverlayState {}",
            msg,
            """match msg {
    .Open(id) => s.layer.show(id, ui.Id.none(), mut cmds)
    .Close => s.layer.dismiss(mut cmds)"""
            + accept
            + "\n}",
            stack=True,
        )
    if name in ("color_area", "color_slider", "color_swatch_picker"):
        extra = ""
        if name == "color_area":
            call = 'hero.color_area(mut v, "area", s.color, t, hero.ColorArea {}) { p => .Set(p) }'
        elif name == "color_slider":
            call = 'hero.color_slider(mut v, "hue", "Hue", s.color, t, hero.ColorSlider {}) { p => .Set(p) }'
        else:
            call = 'hero.color_swatch_picker(mut v, "palette", s.palette.view_of(), s.color.value, t) { move event => .Color(move event) }'
            extra = (
                "\npalette: Vec<hero.core.PickerColor> = ["
                + COLOR
                + ", hero.core.PickerColor.hsb(145.0, 0.7, 0.8)]"
            )
            return app(
                name,
                call,
                "color: hero.ColorPickerState = hero.ColorPickerState { value: "
                + COLOR
                + " }"
                + extra,
                "Color { event: hero.ColorEvent }",
                "match msg { .Color(e) => s.color.apply(e, mut cmds) }",
            )
        return app(
            name,
            call,
            "color: hero.core.PickerColor = " + COLOR + extra,
            "Set { color: hero.core.PickerColor }",
            "match msg { .Set(p) => s.color = p }",
        )
    if name in ("color_field", "color_picker"):
        call = f'hero.{name}(mut v, "color", "Accent", s.color, t, hero.Input {{}}) {{ move e => .Color(move e) }}'
        if name == "color_picker":
            call = 'let opts = hero.ColorPicker { anchor: .Some(ui.Rect.new(60.0, 20.0, 128.0, 48.0)) }\nhero.color_picker(mut v, "color", "Accent", s.color, t, opts) { move e => .Color(move e) }'
        return app(
            name,
            call,
            "color: hero.ColorPickerState = hero.ColorPickerState { value: "
            + COLOR
            + " }",
            "Color { event: hero.ColorEvent }",
            "match msg { .Color(e) => s.color.apply(e, mut cmds) }",
            stack=name == "color_picker",
        )
    if name in ("calendar", "range_calendar"):
        single = name == "calendar"
        field = (
            "day: Option<hero.core.DateValue> = .None"
            if single
            else "range: hero.core.DateRangePickerState = hero.core.DateRangePickerState {}"
        )
        selected = "s.day" if single else "s.range"
        pick = "s.day = .Some(day)" if single else "let _ = s.range.pick(day)"
        return app(
            name,
            f'hero.{name}(mut v, "month", s.nav, {selected}, t, hero.Calendar {{}}) {{ e => .Calendar(e) }}',
            "nav: hero.core.CalendarNavState = hero.core.CalendarNavState { focused: "
            + DATE
            + " }\n"
            + field,
            "Calendar { event: hero.CalendarEvent }",
            """match msg {
    .Calendar(e) => {
        if hero.calendar_change(mut s.nav, e, mut cmds) is .Some(day) { """
            + pick
            + """ }
    }
}""",
        )
    if name in ("date_field", "time_field"):
        fields = (
            "field: hero.core.DateFieldState = hero.core.DateFieldState { value: "
            + DATE
            + " }"
            if name == "date_field"
            else "field: hero.core.TimeFieldState = hero.core.TimeFieldState {}"
        )
        arg = ", hero.TimeField {}" if name == "time_field" else ""
        return app(
            name,
            f'hero.{name}(mut v, "field", s.field{arg}, t, hero.Input {{}}) {{ move e => .Edit(move e) }}',
            fields,
            "Edit { event: hero.SegmentEvent }",
            "match msg { .Edit(e) => hero.edit_"
            + name.split("_")[0]
            + "(mut s.field, e, mut cmds) }",
        )
    if name in ("date_picker", "date_range_picker"):
        init = (
            "hero.DatePickerState.single(" + DATE + ")"
            if name == "date_picker"
            else "hero.DatePickerState.between(hero.core.DateRange.between("
            + DATE
            + ", "
            + END
            + "))"
        )
        return app(
            name,
            f'hero.{name}(mut v, "picker", s.picker, t, hero.DatePicker {{ label: "Schedule" }}) {{ move e => .Date(move e) }}',
            "picker: hero.DatePickerState = " + init,
            "Date { event: hero.DateEvent }",
            "match msg { .Date(e) => s.picker.apply(e, mut cmds) }",
        )
    raise ValueError(f"No runnable app for {name}")
