//! Static API specs for Date, Time & Color (part 2: `DatePicker`, `TimeField`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const DATE_PICKER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Date, Time & Color · adoreka-headless",
    title: "Date Picker",
    description: "Segmented Year-Month-Day spinbuttons paired with an Escape-dismissible Calendar dialog popover (single and range modes).",
    badge: Some("Popover"),
    styled_code: r#"use adoreka_kit::ui::calendar::{self, CalendarDate};
use adoreka_kit::ui::date_picker;
use dioxus::prelude::*;

#[component]
pub fn ReleaseDatePicker() -> Element {
    let seed = CalendarDate::new(2026, 6, 15);
    rsx! {
        date_picker::Root { open: None, default_value: seed,
            date_picker::Input {
                date_picker::YearSegment {}
                date_picker::Separator {}
                date_picker::MonthSegment {}
                date_picker::Separator {}
                date_picker::DaySegment {}
                date_picker::Trigger { aria_label: "Open calendar", "Pick" }
            }
            date_picker::Popover {
                calendar::Root { default_value: seed, default_view: seed,
                    calendar::Header { calendar::MonthTitle {} }
                    calendar::Grid {}
                }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::calendar::CalendarDate;
use adoreka_kit::ui::date_picker;
use dioxus::prelude::*;

#[component]
pub fn HeadlessDatePicker() -> Element {
    let seed = CalendarDate::new(2026, 6, 15);
    rsx! {
        date_picker::Root { open: None, default_value: seed,
            date_picker::Input {
                date_picker::YearSegment {}
                date_picker::Separator {}
                date_picker::MonthSegment {}
                date_picker::Separator {}
                date_picker::DaySegment {}
                date_picker::Trigger { "Open" }
            }
        }
    }
}"#,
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
    styled_code: r"use adoreka_kit::ui::time_field::{self, TimeSegmentKind, TimeValue};
use dioxus::prelude::*;

#[component]
pub fn ScheduleTimeField() -> Element {
    rsx! {
        time_field::Root { value: None, default_value: TimeValue::new(14, 30, 0), hour_12: false,
            time_field::Segment { kind: TimeSegmentKind::Hour }
            time_field::Separator {}
            time_field::Segment { kind: TimeSegmentKind::Minute }
            time_field::Separator {}
            time_field::Segment { kind: TimeSegmentKind::Second }
        }
    }
}",
    headless_code: r"use adoreka_kit::ui::time_field::{self, TimeSegmentKind, TimeValue};
use dioxus::prelude::*;

#[component]
pub fn HeadlessTimeField() -> Element {
    rsx! {
        time_field::Root { value: None, default_value: TimeValue::new(9, 15, 0), hour_12: true,
            time_field::Segment { kind: TimeSegmentKind::Hour }
            time_field::Separator {}
            time_field::Segment { kind: TimeSegmentKind::Minute }
            time_field::Period {}
        }
    }
}",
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
