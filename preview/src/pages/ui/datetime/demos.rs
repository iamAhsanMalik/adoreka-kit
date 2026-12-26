//! Live interactive demos for all 4 Date, Time & Color primitives.

use adoreka_kit::ui::calendar::{self, CalendarDate, DateRange};
use adoreka_kit::ui::color_picker::{self, HsvColor};
use adoreka_kit::ui::date_picker;
use adoreka_kit::ui::time_field::{self, TimeSegmentKind, TimeValue};
use dioxus::prelude::*;

pub fn render_calendar(_s: bool) -> Element {
    let view = CalendarDate::new(2026, 6, 15);
    let range = DateRange::new(CalendarDate::new(2026, 6, 10), CalendarDate::new(2026, 6, 18));
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 1rem;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.375rem;", "Single Date" }
                calendar::Root { default_value: view, default_view: view,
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
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.375rem;", "Date Range" }
                calendar::Range { default_value: range, default_view: view,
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
        }
    }
}

pub fn render_color_picker(_s: bool) -> Element {
    rsx! { ColorPickerDemo {} }
}

#[component]
fn ColorPickerDemo() -> Element {
    let mut color = use_signal(|| HsvColor::new(210.0, 0.72, 0.9));
    let cur = *color.read();
    let hex = cur.to_hex();
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem; max-width: 18rem;",
            color_picker::Root {
                value: Some(cur),
                on_value_change: move |next: HsvColor| color.set(next),
                color_picker::Area { color_picker::Thumb {} }
                color_picker::HueSlider {}
                div { style: "display: flex; gap: 0.5rem; align-items: center;",
                    color_picker::Swatch {}
                    color_picker::SaturationInput {}
                    color_picker::ValueInput {}
                }
            }
            span { style: "font-size: 0.75rem; font-family: var(--kit-font-mono); color: var(--kit-fg-secondary);", "Hex: {hex}" }
        }
    }
}

pub fn render_date_picker(_s: bool) -> Element {
    let seed = CalendarDate::new(2026, 6, 15);
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1.5rem; align-items: flex-start;",
            date_picker::Root { open: None, default_value: seed,
                date_picker::Input {
                    date_picker::YearSegment {}
                    date_picker::Separator {}
                    date_picker::MonthSegment {}
                    date_picker::Separator {}
                    date_picker::DaySegment {}
                    date_picker::Trigger { "📅" }
                }
                date_picker::Popover {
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
            }
            date_picker::Range { default_value: DateRange::new(seed, seed.add_days(5)),
                date_picker::Input { aria_label: "Date range start",
                    date_picker::YearSegment {}
                    date_picker::Separator {}
                    date_picker::MonthSegment {}
                    date_picker::Separator {}
                    date_picker::DaySegment {}
                    date_picker::Trigger { "Range" }
                }
                date_picker::Popover {
                    calendar::Range { default_value: DateRange::new(seed, seed.add_days(5)), default_view: seed,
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
            }
        }
    }
}

pub fn render_time_field(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1.5rem; align-items: center;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;", "24-Hour Format" }
                time_field::Root { value: None, default_value: TimeValue::new(14, 30, 0),
                    time_field::Segment { kind: TimeSegmentKind::Hour }
                    time_field::Separator {}
                    time_field::Segment { kind: TimeSegmentKind::Minute }
                    time_field::Separator {}
                    time_field::Segment { kind: TimeSegmentKind::Second }
                }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;", "12-Hour (AM/PM)" }
                time_field::Root { value: None, default_value: TimeValue::new(9, 15, 0), hour_12: true,
                    time_field::Segment { kind: TimeSegmentKind::Hour }
                    time_field::Separator {}
                    time_field::Segment { kind: TimeSegmentKind::Minute }
                    time_field::Period {}
                }
            }
        }
    }
}
