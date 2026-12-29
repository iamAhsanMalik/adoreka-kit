//! Dedicated per-component documentation pages for all 4 Date, Time & Color primitives.

mod demos;
mod specs;
mod specs_b;

use super::doc_shell::UiComponentEntry;

/// Registry entries for all 4 Date, Time & Color primitives in `adoreka-headless`.
pub const DATETIME_ENTRIES: &[UiComponentEntry] = &[
    UiComponentEntry {
        id: "ui-calendar",
        hash: "/ui/calendar",
        label: "Calendar",
        group: "Date, Time & Color",
        badge: Some("S / Range"),
        summary: "Pure-Rust Gregorian calendar grid supporting single-date and date-range modes.",
        spec: &specs::CALENDAR_SPEC,
        render: demos::render_calendar,
    },
    UiComponentEntry {
        id: "ui-color-picker",
        hash: "/ui/color-picker",
        label: "Color Picker",
        group: "Date, Time & Color",
        badge: Some("HSV"),
        summary: "2D saturation/value area, Hue slider, numeric S/V inputs, and live hex swatch.",
        spec: &specs::COLOR_PICKER_SPEC,
        render: demos::render_color_picker,
    },
    UiComponentEntry {
        id: "ui-date-picker",
        hash: "/ui/date-picker",
        label: "Date Picker",
        group: "Date, Time & Color",
        badge: Some("Popover"),
        summary: "Segmented Y-M-D spinbuttons paired with an Escape-dismissible calendar dialog.",
        spec: &specs_b::DATE_PICKER_SPEC,
        render: demos::render_date_picker,
    },
    UiComponentEntry {
        id: "ui-time-field",
        hash: "/ui/time-field",
        label: "Time Field",
        group: "Date, Time & Color",
        badge: Some("12h / 24h"),
        summary: "Segmented hour, minute, and second spinbuttons with 12-hour AM/PM toggle.",
        spec: &specs_b::TIME_FIELD_SPEC,
        render: demos::render_time_field,
    },
];
