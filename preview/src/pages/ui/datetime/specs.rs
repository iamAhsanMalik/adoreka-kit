//! Static API specs for all 4 Date, Time & Color primitives.

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const CALENDAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Date, Time & Color · adoreka-headless",
    title: "Calendar",
    description: "Pure-Rust proleptic Gregorian calendar supporting single-date (Root) and range selection (Range) with zero external date crates.",
    badge: Some("S / Range"),
    styled_code: r#"use adoreka_kit::ui::calendar::{self, CalendarDate};
use dioxus::prelude::*;

#[component]
pub fn BookingCalendar() -> Element {
    let seed = CalendarDate::new(2026, 6, 15);
    rsx! {
        calendar::Root { default_value: seed, default_view: seed,
            calendar::Header {
                calendar::MonthTitle {}
                calendar::Navigation {
                    calendar::PreviousMonthButton { "‹" }
                    calendar::NextMonthButton { "›" }
                }
            }
            calendar::Grid {}
        }
    }
}"#,
    headless_code: r"use adoreka_kit::ui::calendar::{self, CalendarDate};
use dioxus::prelude::*;

#[component]
pub fn HeadlessCalendar() -> Element {
    let seed = CalendarDate::new(2026, 6, 15);
    rsx! {
        calendar::Root { default_value: seed,
            calendar::Header { calendar::MonthTitle {} }
            calendar::Grid {}
        }
    }
}",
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
    styled_code: r"use adoreka_kit::ui::color_picker::{self, HsvColor};
use dioxus::prelude::*;

#[component]
pub fn BrandColorPicker() -> Element {
    let mut color = use_signal(|| HsvColor::new(210.0, 0.72, 0.9));
    rsx! {
        color_picker::Root {
            value: Some(*color.read()),
            on_value_change: move |next| color.set(next),
            color_picker::Area { color_picker::Thumb {} }
            color_picker::HueSlider {}
            color_picker::Swatch {}
            color_picker::SaturationInput {}
            color_picker::ValueInput {}
        }
    }
}",
    headless_code: r"use adoreka_kit::ui::color_picker::{self, HsvColor};
use dioxus::prelude::*;

#[component]
pub fn HeadlessColorPicker() -> Element {
    rsx! {
        color_picker::Root { value: None, default_value: HsvColor::default(),
            color_picker::Area { color_picker::Thumb {} }
            color_picker::HueSlider {}
        }
    }
}",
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
