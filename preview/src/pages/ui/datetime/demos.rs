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
    let presets: [(&str, HsvColor); 6] = [
        ("Ocean", HsvColor::new(217.0, 0.84, 0.92)),
        ("Emerald", HsvColor::new(158.0, 0.82, 0.72)),
        ("Amber", HsvColor::new(38.0, 0.92, 0.96)),
        ("Crimson", HsvColor::new(0.0, 0.78, 0.92)),
        ("Violet", HsvColor::new(258.0, 0.65, 0.96)),
        ("Slate", HsvColor::new(240.0, 0.08, 0.25)),
    ];
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1.25rem; align-items: flex-start;",
            color_picker::Root {
                value: Some(cur),
                on_value_change: move |next: HsvColor| color.set(next),
                color_picker::Area { color_picker::Thumb {} }
                color_picker::HueSlider {}
                div { style: "display: flex; gap: 0.5rem; align-items: flex-end; flex-wrap: wrap;",
                    color_picker::Swatch {}
                    label { style: "display: flex; flex-direction: column; gap: 0.125rem; font-size: 0.6875rem; color: var(--kit-fg-muted);",
                        "Sat %"
                        color_picker::SaturationInput {}
                    }
                    label { style: "display: flex; flex-direction: column; gap: 0.125rem; font-size: 0.6875rem; color: var(--kit-fg-muted);",
                        "Val %"
                        color_picker::ValueInput {}
                    }
                }
            }
            div { style: "display: flex; flex-direction: column; gap: 0.75rem; flex: 1; min-width: 14rem;",
                div {
                    style: "padding: 1rem; border-radius: 8px; border: 1px solid var(--kit-border); background-color: var(--kit-surface); display: flex; flex-direction: column; gap: 0.5rem;",
                    div { style: "display: flex; align-items: center; gap: 0.625rem;",
                        span {
                            style: "width: 2.25rem; height: 2.25rem; border-radius: 6px; border: 1px solid var(--kit-border); background-color: {hex}; flex-shrink: 0;",
                        }
                        div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                            strong { style: "font-size: 0.875rem; color: var(--kit-fg);", "Live Swatch Preview" }
                            code { style: "font-size: 0.75rem; font-family: var(--kit-font-mono); color: var(--kit-fg-secondary);", "{hex}" }
                        }
                    }
                    div { style: "display: flex; gap: 0.375rem; flex-wrap: wrap;",
                        for (name, preset) in presets {
                            button {
                                key: "{name}",
                                r#type: "button",
                                aria_label: "Pick {name} preset",
                                title: "{name}",
                                style: format!("width: 2rem; height: 2rem; border-radius: 6px; background-color: {}; cursor: pointer; {}", preset.to_hex(), if hex == preset.to_hex() { "border: 2px solid var(--kit-fg, currentColor); box-shadow: 0 0 0 2px var(--kit-accent, currentColor);" } else { "border: 1px solid var(--kit-border);" }),
                                onclick: move |_| color.set(preset),
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn render_date_picker(_s: bool) -> Element {
    let seed = CalendarDate::new(2026, 6, 15);
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1.5rem; align-items: flex-start;",
            div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Single Date" }
                date_picker::Root { open: None, default_value: seed,
                date_picker::Input {
                    date_picker::YearSegment {}
                    date_picker::Separator {}
                    date_picker::MonthSegment {}
                    date_picker::Separator {}
                    date_picker::DaySegment {}
                    date_picker::Trigger { aria_label: "Open calendar",
                        svg {
                            width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                            stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                            "aria-hidden": "true",
                            rect { x: "3", y: "4", width: "18", height: "18", rx: "2" }
                            line { x1: "16", y1: "2", x2: "16", y2: "6" }
                            line { x1: "8", y1: "2", x2: "8", y2: "6" }
                            line { x1: "3", y1: "10", x2: "21", y2: "10" }
                        }
                    }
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
            }
            div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Date Range" }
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
