//! Unit and SSR WAI-ARIA tests for Wave 3A-3 calendar, toast, color picker, and workspace widgets.

use std::collections::HashSet;

use adoreka_headless::prelude::*;
use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[test]
fn pure_math_calendar_color_virtual_diff_dock_editor_grid_and_theme() {
    assert!(CalendarDate::is_leap_year(2024));
    assert!(!CalendarDate::is_leap_year(2100));
    assert_eq!(CalendarDate::days_in_month(2024, 2), 29);
    assert_eq!(CalendarDate::days_in_month(2026, 2), 28);
    let jan31 = CalendarDate::new(2026, 1, 31);
    assert_eq!(jan31.add_months(1).format_iso(), "2026-02-28");
    assert_eq!(jan31.add_days(1).format_iso(), "2026-02-01");
    let weeks = jan31.month_grid_weeks();
    assert!((4..=6).contains(&weeks.len()));
    assert_eq!(weeks[0].len(), 7);
    let range = DateRange::new(CalendarDate::new(2026, 5, 10), CalendarDate::new(2026, 5, 1));
    assert!(range.contains(CalendarDate::new(2026, 5, 5)));
    assert!(!range.contains(CalendarDate::new(2026, 5, 11)));

    let red = HsvColor::from_rgb(255, 0, 0);
    assert_eq!(red.to_rgb(), (255, 0, 0));
    assert_eq!(red.to_hex(), "#ff0000");

    let (start, end, top, bottom) = virtual_range(100, 40.0, 200.0, 400.0, 2);
    assert_eq!((start, end), (8, 17));
    assert!((top - 320.0).abs() < 1e-6);
    assert!((bottom - 3320.0).abs() < 1e-6);

    let lines = compute_line_diff("a\nb\n", "a\nc\n");
    assert!(lines.iter().any(|l| l.kind == DiffLineKind::Removed && l.text == "b"));
    assert!(lines.iter().any(|l| l.kind == DiffLineKind::Added && l.text == "c"));

    let layout = DockLayoutState {
        split_pct: 35,
        zoomed_pane: Some("main".into()),
        active_tab: Some("code".into()),
    };
    let encoded = dock::encode_layout(&layout);
    assert_eq!(dock::decode_layout(&encoded), layout);

    assert_eq!(editor::count_lines("one\ntwo\nthree"), 3);
    assert_eq!(editor::end_line_col("one\ntwo"), (2, 4));

    let rect = GridItemRect::new(10, 0, 4, 2);
    let clamped = grid_layout::clamp_item_rect(&rect, 12);
    assert_eq!(clamped.col, 8);
    assert_eq!(grid_layout::nudge_item_rect(&clamped, -2, 1, 12).col, 6);
    let resized = grid_layout::resize_item_rect(&clamped, 2, 1, 12);
    assert_eq!((resized.col, resized.col_span), (6, 6));

    assert_eq!(ThemeMode::parse("DARK"), Some(ThemeMode::Dark));
    assert_eq!(ThemeMode::Light.next(), ThemeMode::Dark);
    assert_eq!(ThemeMode::Dark.next(), ThemeMode::System);
    assert_eq!(ThemeMode::System.next(), ThemeMode::Light);
}

#[test]
fn ssr_calendar_date_picker_toast_and_color_picker() {
    #[component]
    fn App() -> Element {
        let d = CalendarDate::new(2026, 3, 15);
        let opts = ToastOptions::new().description("Saved").variant(ToastVariant::Solid);
        let _ = opts.clone();
        let _ = ToastUpdate::new().title("Updated").toast_type(ToastType::Success);
        rsx! {
            calendar::Root {
                default_value: Some(d),
                calendar::Header {
                    calendar::MonthTitle {}
                    calendar::Navigation {
                        calendar::PreviousMonthButton { "<" }
                        calendar::NextMonthButton { ">" }
                    }
                }
                calendar::Grid {}
            }
            date_picker::Root {
                open: Some(true),
                default_value: d,
                date_picker::Input {
                    date_picker::YearSegment {}
                    date_picker::Separator {}
                    date_picker::MonthSegment {}
                    date_picker::Separator {}
                    date_picker::DaySegment {}
                }
                date_picker::Trigger { "Pick" }
                date_picker::Popover { "Calendar" }
            }
            toast::Provider {
                position: ToastPosition::TopRight,
                toast::List {
                    toast::Root {
                        toast_type: ToastType::Error,
                        toast::Title { "Oops" }
                        toast::Description { "Retry" }
                        toast::Action { "Again" }
                        toast::Close { "x" }
                    }
                }
            }
            color_picker::Root {
                value: Some(HsvColor::new(120.0, 1.0, 1.0)),
                color_picker::Area { color_picker::Thumb {} }
                color_picker::HueSlider {}
                color_picker::SaturationInput {}
                color_picker::ValueInput {}
                color_picker::Swatch {}
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("role=\"grid\"") && html.contains("role=\"gridcell\""));
    assert!(html.contains("data-slot=\"date-picker-popover\"") && html.contains("2026"));
    assert!(html.contains("role=\"alert\"") && html.contains("aria-live=\"polite\""));
    assert!(html.contains("data-slot=\"color-swatch\"") && html.contains("#00ff00"));
}

#[test]
fn ssr_lists_navigation_and_layout_primitives() {
    #[component]
    fn App() -> Element {
        let mut expanded = HashSet::new();
        expanded.insert("src".to_string());
        rsx! {
            drag_and_drop_list::Root {
                default_items: vec!["A".into(), "B".into()],
                drag_and_drop_list::Instructions { "Space to grab" }
                drag_and_drop_list::LiveRegion {}
                drag_and_drop_list::Items {
                    drag_and_drop_list::Item { index: 0, "A" }
                    drag_and_drop_list::DropIndicator { active: true }
                }
            }
            virtual_list::Root {
                total_items: 50,
                render_item: Callback::new(|i| rsx! { "Row {i}" }),
            }
            carousel::Root {
                active_index: Some(0),
                carousel::Viewport {
                    carousel::Track {
                        carousel::Slide { index: 0, "One" }
                        carousel::Slide { index: 1, "Two" }
                    }
                }
                carousel::Previous { "<" }
                carousel::Next { ">" }
                carousel::Indicators { carousel::Indicator { index: 0 } }
            }
            command::Root {
                command::Input {}
                command::List {
                    command::Group {
                        command::GroupLabel { "Actions" }
                        command::Item { index: 0, value: "open", "Open" }
                    }
                    command::Separator {}
                    command::Empty { "No commands" }
                }
            }
            tree_view::Root {
                default_expanded: expanded,
                tree_view::Item {
                    id: "src",
                    tree_view::Trigger { tree_view::Indicator { ">" } "src" }
                    tree_view::Content {
                        tree_view::Item { id: "lib", level: 2, tree_view::Trigger { "lib.rs" } }
                    }
                }
            }
            resizable::Group {
                resizable::Panel { primary: true, "Left" }
                resizable::Handle {}
                resizable::Panel { "Right" }
            }
            stepper::Root {
                active_step: Some(1),
                stepper::Item {
                    step: 0,
                    stepper::Trigger { stepper::Indicator { "1" } stepper::Title { "Plan" } }
                    stepper::Description { "Done" }
                }
                stepper::Separator {}
                stepper::Item { step: 1, stepper::Trigger { stepper::Title { "Build" } } }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("aria-live=\"assertive\"") && html.contains("data-slot=\"dnd-item\""));
    assert!(html.contains("data-slot=\"virtual-list\"") && html.contains("Row 0"));
    assert!(
        html.contains("aria-roledescription=\"carousel\"")
            && html.contains("aria-roledescription=\"slide\"")
    );
    assert!(html.contains("data-slot=\"command-list\"") && html.contains("Open"));
    assert!(html.contains("role=\"tree\"") && html.contains("role=\"treeitem\""));
    assert!(html.contains("data-slot=\"resizable-handle\"") && html.contains("role=\"separator\""));
    assert!(html.contains("aria-current=\"step\"") && html.contains("Build"));
}

#[test]
fn ssr_data_display_workspace_and_theme_primitives() {
    #[component]
    fn App() -> Element {
        let diff_lines = compute_line_diff("hello\n", "world\n");
        rsx! {
            description_list::Root {
                description_list::Item {
                    description_list::Term { "Status" }
                    description_list::Details { "Ready" }
                }
            }
            diff::Root {
                original: "hello\n".to_string(),
                modified: "world\n".to_string(),
                mode: Some(DiffMode::Unified),
                diff::Header {
                    diff::Title { "lib.rs" }
                    diff::Stats {}
                    diff::ModeToggle {}
                }
                diff::Body { lines: diff_lines }
            }
            dock::Root {
                dock::Split {
                    dock::Pane {
                        id: "main",
                        dock::Header {
                            dock::TabList { dock::Tab { active: true, "App" } }
                            dock::ZoomButton { zoomed: false, "+" }
                            dock::CloseButton { "x" }
                        }
                        dock::Panel { "Workspace" }
                    }
                }
            }
            editor::Root {
                value: Some("fn main() {}\n".to_string()),
                editor::Toolbar { "Fmt" }
                editor::Body { editor::Gutter {} editor::Input {} }
                editor::Status {}
            }
            grid_layout::Root {
                grid_layout::Item {
                    rect: GridItemRect::new(0, 0, 6, 2),
                    grid_layout::Handle { "::" }
                    grid_layout::ResizeHandle { "/" }
                }
            }
            status_bar::Root {
                status_bar::Section {
                    align: StatusSectionAlign::Start,
                    status_bar::Item { "main" }
                    status_bar::Separator {}
                    status_bar::Item { "UTF-8" }
                }
            }
            theme::Provider {
                default_mode: ThemeMode::Dark,
                theme::Toggle { "Switch" }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("<dl") && html.contains("<dt") && html.contains("<dd"));
    assert!(html.contains("data-slot=\"diff\"") && html.contains("+1 -1"));
    assert!(html.contains("data-slot=\"dock-pane\"") && html.contains("role=\"tabpanel\""));
    assert!(html.contains("data-slot=\"editor-gutter\"") && html.contains("Ln 2, Col 1"));
    assert!(
        html.contains("data-slot=\"grid-layout-item\"") && html.contains("grid-column: 1 / span 6")
    );
    assert!(html.contains("data-slot=\"status-bar\"") && html.contains("UTF-8"));
    assert!(html.contains("data-theme=\"dark\"") && html.contains("data-slot=\"theme-toggle\""));
}
