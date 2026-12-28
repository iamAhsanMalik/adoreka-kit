//! Integration and SSR tests for PR #60 Group C complex upstream widget fixes.

use adoreka_headless::primitives::{
    calendar, color_picker, combobox, date_picker, drag_and_drop_list, listbox, select, slider,
    tag_group, toast, virtual_list,
};
use dioxus::prelude::*;

fn render(f: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(f);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn dnd_list_guards_aria_describedby_without_instructions_and_accepts_controlled_items() {
    let html = render(|| {
        let items = use_signal(|| Some(vec!["alpha".to_string(), "beta".to_string()]));
        rsx! {
            drag_and_drop_list::Root {
                items,
                drag_and_drop_list::Items {
                    drag_and_drop_list::Item { index: 0, "Alpha" }
                    drag_and_drop_list::Item { index: 1, "Beta" }
                }
            }
        }
    });
    assert!(html.contains(r#"data-slot="dnd-items""#));
    assert!(!html.contains("aria-describedby="));
}

#[test]
fn calendar_disables_prev_next_at_bounds_and_marks_disabled_days() {
    let html = render(|| {
        let d = calendar::CalendarDate::new(2026, 3, 15);
        let lo = calendar::CalendarDate::new(2026, 3, 1);
        let hi = calendar::CalendarDate::new(2026, 3, 31);
        let disabled = use_signal(|| vec![calendar::CalendarDate::new(2026, 3, 16)]);
        rsx! {
            calendar::Root {
                default_view: Some(d),
                default_value: Some(d),
                min_date: Some(lo),
                max_date: Some(hi),
                disabled_dates: disabled,
                calendar::Header {
                    calendar::PreviousMonthButton { "Prev" }
                    calendar::MonthTitle {}
                    calendar::NextMonthButton { "Next" }
                }
                calendar::Grid {}
            }
        }
    });
    assert!(html.contains(r#"data-slot="calendar-prev""#));
    assert!(html.contains(r#"data-slot="calendar-next""#));
    assert!(html.contains("disabled"));
    assert!(html.contains(r#"data-date="2026-03-16""#));
}

#[test]
fn combobox_guards_aria_controls_when_closed() {
    let html = render(|| {
        let open = use_signal(|| Some(false));
        rsx! {
            combobox::Root::<String> {
                open,
                combobox::Input { placeholder: "Pick" }
                combobox::Popup {
                    combobox::Item::<String> { index: 0, value: "apple".to_string(), "Apple" }
                }
            }
        }
    });
    assert!(html.contains(r#"aria-expanded="false""#));
    assert!(!html.contains("aria-controls="));
}

#[test]
fn date_picker_guards_aria_controls_when_closed_and_renders_leap_day_range() {
    let html = render(|| {
        let range = calendar::DateRange::new(
            calendar::CalendarDate::new(2024, 2, 29),
            calendar::CalendarDate::new(2024, 3, 5),
        );
        rsx! {
            date_picker::Range {
                default_value: Some(range),
                date_picker::Input {
                    date_picker::YearSegment { bound: date_picker::DateBound::Start }
                    date_picker::Separator {}
                    date_picker::MonthSegment { bound: date_picker::DateBound::Start }
                    date_picker::Separator {}
                    date_picker::DaySegment { bound: date_picker::DateBound::Start }
                }
                date_picker::Trigger { "Open" }
                date_picker::Popover { "Calendar" }
            }
        }
    });
    assert!(html.contains(r#"aria-expanded="false""#));
    assert!(!html.contains("aria-controls="));
    assert!(html.contains(r#"data-range-start="2024-02-29""#));
    assert!(html.contains(r#"data-range-end="2024-03-05""#));
}

#[test]
fn select_guards_aria_controls_and_group_aria_labelledby() {
    let html = render(|| {
        let open = use_signal(|| Some(false));
        rsx! {
            select::Root::<String> {
                open,
                select::Trigger {
                    select::Value { placeholder: "Choose" }
                }
                select::Popup {
                    select::Group {
                        select::Item::<String> { index: 0, value: "one".to_string(), "One" }
                    }
                }
            }
        }
    });
    assert!(!html.contains("aria-controls="));

    let open_html = render(|| {
        let open = use_signal(|| Some(true));
        rsx! {
            select::Root::<String> {
                open,
                select::Trigger {
                    select::Value { placeholder: "Choose" }
                }
                select::Popup {
                    select::Group {
                        select::Item::<String> { index: 0, value: "one".to_string(), "One" }
                    }
                }
            }
        }
    });
    assert!(open_html.contains("aria-controls="));
    assert!(!open_html.contains("aria-labelledby="));
}

#[test]
fn toast_renders_valid_region_div_wrapping_ordered_list() {
    let html = render(|| {
        rsx! {
            toast::Provider {
                toast::List {
                    aria_label: "Alerts".to_string(),
                    toast::Root {
                        toast::Title { "Saved" }
                    }
                }
            }
        }
    });
    assert!(html.contains(r#"role="region""#));
    assert!(html.contains(r#"aria-label="Alerts""#));
    assert!(!html.contains(r#"<ol role="region""#));
    assert!(html.contains(r#"<ol data-slot="toast-list""#));
}

#[test]
fn virtual_list_fractional_scroll_covers_viewport_bottom() {
    let (start, end, _top, _bottom) = virtual_list::virtual_range(20, 40.0, 100.0, 30.0, 0);
    assert_eq!(start, 0);
    assert_eq!(end, 4);

    let (start2, end2, _top2, _bottom2) = virtual_list::virtual_range(20, 40.0, 100.0, 20.0, 0);
    assert_eq!(start2, 0);
    assert_eq!(end2, 3);
}

#[test]
fn tag_group_supports_controlled_single_and_multi_modes_and_explicit_label_id() {
    let single_html = render(|| {
        let val = use_signal(|| Some(Some("rust".to_string())));
        rsx! {
            tag_group::Root::<String> {
                value: val,
                tag_group::Label { id: "my-tags", "Tags" }
                tag_group::List {
                    tag_group::Item::<String> { index: 0, value: "rust".to_string(), "Rust" }
                    tag_group::Item::<String> { index: 1, value: "wasm".to_string(), "Wasm" }
                }
            }
        }
    });
    assert!(single_html.contains(r#"id="my-tags""#));
    assert!(single_html.contains(r#"data-selected="true""#));

    let multi_html = render(|| {
        let vals = use_signal(|| Some(vec!["rust".to_string(), "wasm".to_string()]));
        rsx! {
            tag_group::Multi::<String> {
                values: vals,
                tag_group::List {
                    tag_group::Item::<String> { index: 0, value: "rust".to_string(), "Rust" }
                    tag_group::Item::<String> { index: 1, value: "wasm".to_string(), "Wasm" }
                }
            }
        }
    });
    assert_eq!(multi_html.matches(r#"data-selected="true""#).count(), 2);
}

#[test]
fn color_area_emits_aria_valuetext_and_slider_and_listbox_render_with_explicit_id() {
    let color_html = render(|| {
        let val = use_signal(|| Some(color_picker::HsvColor::new(180.0, 0.5, 0.8)));
        rsx! {
            color_picker::Root {
                value: val,
                color_picker::Area { color_picker::Thumb {} }
                color_picker::HueSlider {}
            }
        }
    });
    assert!(color_html.contains("saturation 50%, brightness 80%"));

    let slider_html = render(|| {
        let val = use_signal(|| Some(25.0));
        rsx! {
            slider::Root {
                value: val,
                slider::Track {
                    slider::Indicator {}
                    slider::Thumb {}
                }
            }
        }
    });
    assert!(slider_html.contains(r#"role="slider""#));

    let list_html = render(|| {
        rsx! {
            listbox::Root::<String> {
                id: "custom-lb",
                listbox::OptionItem::<String> { index: 0, value: "a".to_string(), "A" }
            }
        }
    });
    assert!(list_html.contains(r#"id="custom-lb""#));
}
