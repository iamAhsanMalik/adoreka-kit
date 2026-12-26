//! Static API specs for all 4 Date, Time & Color primitives.

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const CALENDAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Date, Time & Color · adoreka-headless",
    title: "Calendar",
    description: "Pure-Rust proleptic Gregorian calendar supporting single-date (Root) and range selection (Range) with zero external date crates.",
    badge: Some("S / Range"),
    styled_code: "use adoreka_kit::ui::calendar::{self, CalendarDate};\nrsx! { calendar::Root { default_value: CalendarDate::new(2026, 6, 15), calendar::Header { calendar::MonthTitle {} calendar::Navigation { calendar::PreviousMonthButton { \"‹\" } calendar::NextMonthButton { \"›\" } } } calendar::Grid {} } }",
    headless_code: "// Works identically with zero CSS.",
    anatomy: "calendar::Root | Range { Header { MonthTitle {} Navigation { PreviousMonthButton {} NextMonthButton {} } } Grid {} }",
    parts: &[
        PartRow {
            name: "calendar::Root / Range",
            role: "div",
            desc: "Single or DateRange coordinator.",
        },
        PartRow {
            name: "calendar::Header / MonthTitle / Navigation",
            role: "div/button",
            desc: "Live-region month title and nav buttons.",
        },
        PartRow {
            name: "calendar::Grid / Day",
            role: "grid/gridcell",
            desc: "7-column accessible month table.",
        },
    ],
    props: &[
        PropRow {
            name: "default_value",
            ty: "Option<CalendarDate> / Option<DateRange>",
            default: "None",
            desc: "Initial selection.",
        },
        PropRow {
            name: "default_view",
            ty: "Option<CalendarDate>",
            default: "today/default",
            desc: "Initially displayed month.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-selected / data-in-range / data-outside-month",
        values: "present",
        target: "calendar-day",
        desc: "Day cell states.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "calendar-day",
        behavior: "Selects date or completes range.",
    }],
    a11y_notes: "MonthTitle uses aria-live=\"polite\" and every Day exposes a full month/year aria-label.",
};

pub const COLOR_PICKER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Date, Time & Color · adoreka-headless",
    title: "Color Picker",
    description: "Pure-Rust HSV ↔ sRGB/Hex color picker with 2D saturation/value surface, Hue slider, numeric inputs, and accessible swatch preview.",
    badge: Some("HSV"),
    styled_code: "use adoreka_kit::ui::color_picker::{self, HsvColor};\nrsx! { color_picker::Root { value: None, default_value: HsvColor::default(), color_picker::Area { color_picker::Thumb {} } color_picker::HueSlider {} color_picker::Swatch {} } }",
    headless_code: "// Omit AdorekaStyles for unstyled HSV controls.",
    anatomy: "color_picker::Root { Area { Thumb {} } HueSlider {} Swatch {} SaturationInput {} ValueInput {} }",
    parts: &[
        PartRow {
            name: "color_picker::Root",
            role: "div",
            desc: "Holds HsvColor state and emits data-color hex.",
        },
        PartRow {
            name: "color_picker::Area / HueSlider",
            role: "application/slider",
            desc: "Keyboard-nudgeable S/V plane and Hue slider.",
        },
        PartRow {
            name: "color_picker::Swatch / SaturationInput / ValueInput",
            role: "img/spinbutton",
            desc: "Preview swatch and percentage inputs.",
        },
    ],
    props: &[PropRow {
        name: "default_value",
        ty: "HsvColor",
        default: "(210, 0.75, 0.9)",
        desc: "Initial HSV color.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-color",
        values: "#rrggbb",
        target: "color-picker",
        desc: "Current lowercase hex string.",
    }],
    keys: &[KeyRow {
        key: "Arrow keys",
        scope: "color-area / hue-slider",
        behavior: "Adjusts saturation, value, or hue angle.",
    }],
    a11y_notes: "HueSlider exposes role=\"slider\" (0..=360); Swatch exposes role=\"img\" with active hex label.",
};

pub const DATE_PICKER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Date, Time & Color · adoreka-headless",
    title: "Date Picker",
    description: "Segmented Year-Month-Day spinbuttons paired with an Escape-dismissible Calendar dialog popover (single and range modes).",
    badge: Some("Popover"),
    styled_code: "use adoreka_kit::ui::date_picker;\nrsx! { date_picker::Root { open: None, date_picker::Input { date_picker::YearSegment {} date_picker::Separator {} date_picker::MonthSegment {} date_picker::Separator {} date_picker::DaySegment {} date_picker::Trigger { \"📅\" } } date_picker::Popover { /* calendar */ } } }",
    headless_code: "// Pure headless spinbuttons + dialog.",
    anatomy: "date_picker::Root | Range { Input { YearSegment {} Separator {} MonthSegment {} DaySegment {} Trigger {} } Popover { /* calendar */ } }",
    parts: &[
        PartRow {
            name: "date_picker::Root / Range",
            role: "div",
            desc: "Coordinates date value and popover state.",
        },
        PartRow {
            name: "date_picker::Year/Month/DaySegment",
            role: "spinbutton",
            desc: "Arrow-key date segments.",
        },
        PartRow {
            name: "date_picker::Trigger / Popover",
            role: "button/dialog",
            desc: "Calendar toggle and dialog container.",
        },
    ],
    props: &[PropRow {
        name: "default_value",
        ty: "CalendarDate / Option<DateRange>",
        default: "2026-01-01",
        desc: "Initial date or range.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state",
        values: "open | closed",
        target: "date-picker",
        desc: "Popover visibility state.",
    }],
    keys: &[KeyRow {
        key: "ArrowUp / ArrowDown / Escape",
        scope: "date-segment",
        behavior: "Increments segment or closes popover.",
    }],
    a11y_notes: "Trigger emits aria-haspopup=\"dialog\" and aria-controls linked to Popover.",
};

pub const TIME_FIELD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Date, Time & Color · adoreka-headless",
    title: "Time Field",
    description: "Accessible segmented time input with Hour, Minute, and Second spinbuttons plus optional 12-hour AM/PM toggle.",
    badge: Some("12h / 24h"),
    styled_code: "use adoreka_kit::ui::time_field::{self, TimeSegmentKind, TimeValue};\nrsx! { time_field::Root { value: None, default_value: TimeValue::new(9, 15, 0), hour_12: true, time_field::Segment { kind: TimeSegmentKind::Hour } time_field::Separator {} time_field::Segment { kind: TimeSegmentKind::Minute } time_field::Period {} } }",
    headless_code: "// Works with zero CSS.",
    anatomy: "time_field::Root { Segment(Hour) Separator {} Segment(Minute) Separator {} Segment(Second) Period {} }",
    parts: &[
        PartRow {
            name: "time_field::Root",
            role: "group",
            desc: "Coordinates TimeValue and 12h/24h mode.",
        },
        PartRow {
            name: "time_field::Segment",
            role: "spinbutton",
            desc: "Wrapping Hour, Minute, or Second button.",
        },
        PartRow { name: "time_field::Period", role: "button", desc: "Toggles AM / PM." },
    ],
    props: &[
        PropRow {
            name: "hour_12",
            ty: "bool",
            default: "false",
            desc: "Enables 12-hour clock display.",
        },
        PropRow {
            name: "default_value",
            ty: "TimeValue",
            default: "00:00:00",
            desc: "Initial time value.",
        },
    ],
    variants_info: &[PropRow {
        name: "TimeSegmentKind",
        ty: "enum",
        default: "required",
        desc: "Hour | Minute | Second",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "time-field | time-segment | time-separator | time-period",
        target: "div/button/span",
        desc: "Time field slots.",
    }],
    keys: &[KeyRow {
        key: "ArrowUp / ArrowDown",
        scope: "time-segment",
        behavior: "Steps unit with wrapping arithmetic.",
    }],
    a11y_notes: "Each segment exposes role=\"spinbutton\", aria-valuemin, aria-valuemax, and aria-valuenow.",
};
