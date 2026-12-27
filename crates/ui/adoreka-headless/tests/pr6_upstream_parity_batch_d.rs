//! Regression tests for PR 6 Wave 2 Batch D complex widget primitives.

use adoreka_headless::primitives::{
    calendar::{self, CalendarDate, DateRange},
    color_picker, date_picker, drag_and_drop_list, pagination, separator,
    sidebar_frame::{SidebarFrame, SidebarNavItem, SidebarNavSection},
    virtual_list,
};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn date_picker_range_and_calendar_range_parity() {
    #[component]
    fn CalendarDateApp() -> Element {
        let range = DateRange {
            start: CalendarDate::new(2026, 12, 10),
            end: CalendarDate::new(2026, 12, 15),
        };
        rsx! {
            date_picker::Range {
                default_value: Some(range),
                disabled: true,
                date_picker::Input {}
            }
            calendar::Range {
                default_value: Some(range),
                calendar::Header {
                    calendar::MonthTitle {}
                    calendar::Navigation {
                        calendar::PreviousMonthButton { "Prev" }
                        calendar::NextMonthButton { "Next" }
                    }
                }
                calendar::Grid {}
            }
        }
    }

    let html = render(CalendarDateApp);
    assert!(html.contains("data-range-start=\"2026-12-10\""));
    assert!(html.contains("data-range-end=\"2026-12-15\""));
    assert!(html.contains("data-disabled"));
    assert!(html.contains("data-month=\"last\""));
    assert!(html.contains("data-month=\"current\""));
    assert!(html.contains("data-month=\"next\""));
    assert!(html.contains("data-selection-start"));
    assert!(html.contains("data-selection-between"));
    assert!(html.contains("data-selection-end"));
    assert!(html.contains("tabindex=\"0\""));
    assert!(html.contains("tabindex=\"-1\""));
}

#[test]
fn color_picker_dnd_and_virtual_list_parity() {
    #[component]
    fn InteractiveWidgetsApp() -> Element {
        rsx! {
            color_picker::Root { disabled: true,
                color_picker::Area { color_picker::Thumb {} }
                color_picker::HueSlider {}
            }
            drag_and_drop_list::Root {
                default_items: vec!["a".to_string(), "b".to_string()],
                drag_and_drop_list::Instructions { "Press Space to grab" }
                drag_and_drop_list::LiveRegion {}
                drag_and_drop_list::Items {
                    drag_and_drop_list::Item { index: 0, "Alpha" }
                    drag_and_drop_list::Item { index: 1, "Beta" }
                }
            }
            virtual_list::Root {
                total_items: 50,
                item_height: 40.0,
                viewport_height: 120.0,
                overscan: 1,
                aria_label: Some("Items".to_string()),
                render_item: Callback::new(|idx| rsx! { span { "Row {idx}" } }),
            }
        }
    }

    let html = render(InteractiveWidgetsApp);
    assert!(html.contains("role=\"group\""));
    assert!(html.contains("aria-orientation=\"horizontal\""));
    assert!(html.contains("aria-valuetext="));
    assert!(html.contains("aria-roledescription=\"sortable list\""));
    assert!(html.contains("aria-grabbed=\"false\""));
    assert!(html.contains("aria-describedby="));
    assert!(html.contains("role=\"status\""));
    assert!(html.contains("aria-setsize=\"50\""));
    assert!(html.contains("aria-posinset=\"1\""));
    assert!(html.contains("data-virtual-index=\"0\""));

    let (start, end, top, bottom) = virtual_list::virtual_range(10, 40.0, 120.0, 9999.0, 1);
    assert_eq!(end, 10);
    assert!(start < end);
    assert!(top >= 0.0);
    assert!(bottom.abs() <= f64::EPSILON);
}

#[test]
fn sidebar_separator_and_pagination_parity() {
    #[component]
    fn NavApp() -> Element {
        let sections = vec![
            SidebarNavSection::new(
                "main",
                vec![
                    SidebarNavItem::new("home", "Home").active(true),
                    SidebarNavItem::new("billing", "Billing").disabled(true),
                ],
            )
            .label("Workspace"),
        ];
        rsx! {
            SidebarFrame { sections }
            separator::Root { decorative: false }
            separator::Root { decorative: true }
            pagination::Root {
                pagination::Content {
                    pagination::Item {
                        pagination::Previous { disabled: true, "Prev" }
                    }
                    pagination::Item {
                        pagination::Link { href: "/page/1".to_string(), disabled: true, "1" }
                    }
                    pagination::Item {
                        pagination::Next { disabled: false, "Next" }
                    }
                }
            }
        }
    }

    let html = render(NavApp);
    assert!(html.contains("aria-labelledby="));
    assert!(html.contains("data-disabled"));
    assert!(html.contains("role=\"separator\""));
    assert!(html.contains("role=\"none\""));
    assert!(!html.contains("href=\"/page/1\""));
    assert!(html.contains("tabindex=\"-1\""));
}
