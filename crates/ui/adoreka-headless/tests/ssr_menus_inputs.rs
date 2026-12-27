//! Unit and SSR WAI-ARIA tests for Wave 3A-2 menus, navigation, select, and form primitives.

use adoreka_headless::prelude::*;
use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[test]
fn unit_helpers_cover_aria_filter_otp_and_time() {
    assert_eq!(aria_bool(true), "true");
    assert_eq!(aria_bool(false), "false");

    assert!(default_combobox_filter("app", "Apple"));
    assert!(default_combobox_filter("  ", "Anything"));
    assert!(!default_combobox_filter("zzz", "Apple"));

    assert!(OtpPattern::Numeric.matches_char('7'));
    assert!(!OtpPattern::Numeric.matches_char('a'));
    assert!(OtpPattern::Alphabetic.matches_char('Z'));
    assert!(OtpPattern::Alphanumeric.matches_char('9'));

    let t = TimeValue::new(0, 5, 59);
    assert_eq!(t.hour_12(), 12);
    assert!(!t.is_pm());
    let pm = t.toggle_period();
    assert_eq!(pm.hour, 12);
    assert!(pm.is_pm());
    assert_eq!(t.add_hours(-1).hour, 23);
    assert_eq!(t.add_minutes(-6).minute, 59);
    assert_eq!(t.add_seconds(2).second, 1);

    assert_eq!(ScrollDirection::Vertical.as_str(), "vertical");
    assert_eq!(ScrollType::Hidden.as_str(), "hidden");
    assert_eq!(DrawerSide::Bottom.as_str(), "bottom");
    assert_eq!(FilterPosition::End.as_str(), "end");
    assert_eq!(IconPosition::Start.as_str(), "start");
    assert_eq!(ScopeStyle::Attached.as_str(), "attached");
}

#[test]
fn ssr_portal_scroll_hover_toolbar_and_breadcrumb() {
    #[component]
    fn App() -> Element {
        let p = use_portal();
        let _ = p.as_usize();
        rsx! {
            portal::PortalIn { portal: p, span { "Moved" } }
            portal::PortalOut { portal: p }
            scroll_area::Root { direction: ScrollDirection::Vertical, scroll_type: ScrollType::Always, "Body" }
            hover_card::Root {
                open: Some(true),
                hover_card::Trigger { "Info" }
                hover_card::Popup { side: ContentSide::Top, align: ContentAlign::Start, "Details" }
            }
            toolbar::Root {
                aria_label: "Formatting".to_string(),
                toolbar::Button { index: 0, "Bold" }
                toolbar::Separator {}
                toolbar::Button { index: 1, "Italic" }
            }
            breadcrumb::Root {
                breadcrumb::List {
                    breadcrumb::Item { breadcrumb::Link { href: "/".to_string(), "Home" } }
                    breadcrumb::Separator { "/" }
                    breadcrumb::Item { breadcrumb::Ellipsis {} }
                    breadcrumb::Item { breadcrumb::Page { "Docs" } }
                }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(
        html.contains("data-slot=\"scroll-area\"") && html.contains("data-direction=\"vertical\"")
    );
    assert!(html.contains("data-slot=\"hover-card-popup\"") && html.contains("Details"));
    assert!(html.contains("role=\"toolbar\"") && html.contains("aria-orientation=\"horizontal\""));
    assert!(html.contains("aria-label=\"Breadcrumb\"") && html.contains("aria-current=\"page\""));
}

#[test]
fn ssr_drawer_and_menus() {
    #[component]
    fn App() -> Element {
        rsx! {
            drawer::Root {
                open: Some(true),
                side: DrawerSide::Right,
                drawer::Trigger { "Open" }
                drawer::Backdrop {}
                drawer::Popup {
                    drawer::Handle {}
                    drawer::Title { "Filters" }
                    drawer::Description { "Refine results" }
                    drawer::Close { "Done" }
                }
            }
            dropdown_menu::Root {
                open: Some(true),
                dropdown_menu::Trigger { "Actions" }
                dropdown_menu::Popup {
                    dropdown_menu::Item::<String> { index: 0, value: "edit".to_string(), "Edit" }
                }
            }
            context_menu::Root {
                open: Some(true),
                context_menu::Trigger { "Canvas" }
                context_menu::Popup {
                    context_menu::Item { index: 0, "Copy" }
                }
            }
            menubar::Root {
                menubar::Menu {
                    index: 0,
                    menubar::Trigger { "File" }
                    menubar::Popup { menubar::Item { "New" } }
                }
            }
            navbar::Root {
                navbar::Nav {
                    index: 0,
                    navbar::Trigger { "Products" }
                    navbar::Popup { navbar::Item { href: "/charts".to_string(), current: true, "Charts" } }
                }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("role=\"dialog\"") && html.contains("data-side=\"right\""));
    assert!(html.contains("aria-haspopup=\"menu\"") && html.contains("role=\"menuitem\""));
    assert!(html.contains("data-slot=\"context-menu-popup\"") && html.contains("Copy"));
    assert!(html.contains("role=\"menubar\"") && html.contains("File"));
    assert!(html.contains("data-slot=\"navbar\"") && html.contains("Products"));
}

#[test]
fn ssr_listbox_select_combobox_slider_and_tag_group() {
    #[component]
    fn App() -> Element {
        rsx! {
            listbox::Root::<String> {
                multiple: true,
                default_value: vec!["a".to_string()],
                listbox::Option::<String> { index: 0, value: "a".to_string(), "Alpha" }
                listbox::Option::<String> { index: 1, value: "b".to_string(), "Beta" }
            }
            select::Root::<String> {
                open: Some(true),
                default_value: Some("apple".to_string()),
                select::Trigger { select::Value { placeholder: "Pick" } select::Icon { "v" } }
                select::Popup {
                    select::Group {
                        select::GroupLabel { "Fruit" }
                        select::Item::<String> {
                            index: 0,
                            value: "apple".to_string(),
                            "Apple"
                            select::ItemIndicator { "*" }
                        }
                    }
                }
            }
            combobox::Root::<String> {
                open: Some(true),
                combobox::Input { placeholder: "Search".to_string() }
                combobox::Popup {
                    combobox::Item::<String> { index: 0, value: "rs".to_string(), "Rust" combobox::ItemIndicator { "+" } }
                    combobox::Empty { "No match" }
                }
            }
            slider::Root {
                value: Some(35.0),
                slider::Track { slider::Indicator {} slider::Thumb { aria_label: "Volume".to_string() } }
            }
            slider::Range {
                default_value: (20.0, 80.0),
                slider::Track {
                    slider::Indicator {}
                    slider::Thumb { index: 0 }
                    slider::Thumb { index: 1 }
                }
            }
            tag_group::Root::<String> {
                default_value: Some("ui".to_string()),
                tag_group::Label { "Tags" }
                tag_group::List {
                    tag_group::Item::<String> {
                        index: 0,
                        value: "ui".to_string(),
                        "UI"
                        tag_group::RemoveButton { "x" }
                    }
                    tag_group::Empty { "None" }
                }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("role=\"listbox\"") && html.contains("aria-multiselectable=\"true\""));
    assert!(html.contains("role=\"combobox\"") && html.contains("aria-selected=\"true\""));
    assert!(html.contains("aria-autocomplete=\"list\"") && html.contains("No match"));
    assert!(html.contains("role=\"slider\"") && html.contains("aria-valuenow=\"35\""));
    assert!(html.contains("data-slot=\"slider-range\"") && html.contains("aria-valuenow=\"80\""));
    assert!(
        html.contains("data-slot=\"tag-group-list\"") && html.contains("aria-label=\"Remove\"")
    );
}

#[test]
fn ssr_form_controls() {
    #[component]
    fn App() -> Element {
        rsx! {
            field::Root {
                invalid: true,
                field::Label { "Email" }
                field::Control { placeholder: "you@example.com".to_string() }
                field::Description { "Work email" }
                field::Error { "Required" }
            }
            fieldset::Root {
                fieldset::Legend { "Preferences" }
            }
            number_field::Root {
                value: Some(12.0),
                min: 0.0,
                max: 50.0,
                number_field::Group {
                    number_field::Decrement { "-" }
                    number_field::Input { aria_label: "Quantity".to_string() }
                    number_field::Increment { "+" }
                }
            }
            otp_input::Root {
                value: Some("12".to_string()),
                length: 4,
                otp_input::Group {
                    otp_input::Slot { index: 0 }
                    otp_input::Separator { "-" }
                    otp_input::Slot { index: 1 }
                }
            }
            rating::Root {
                value: Some(3.0),
                rating::Item { value: 1, "*" }
                rating::Item { value: 2, "*" }
                rating::Item { value: 3, "*" }
            }
            search_field::Root {
                value: Some("dioxus".to_string()),
                search_field::Control {
                    search_field::Scope { "Docs" }
                    search_field::ScopeCombobox {}
                    search_field::Input {}
                    search_field::Clear { "x" }
                    search_field::Spinner {}
                    search_field::Shortcut { "Ctrl+K" }
                }
                search_field::Dropdown {
                    search_field::Group {
                        search_field::GroupLabel { "Results" }
                        search_field::Option { value: "kit".to_string(), "Kit" }
                    }
                    search_field::Empty { "No results" }
                }
            }
            time_field::Root {
                value: Some(TimeValue::new(14, 30, 0)),
                hour_12: true,
                time_field::Segment { kind: TimeSegmentKind::Hour }
                time_field::Separator {}
                time_field::Segment { kind: TimeSegmentKind::Minute }
                time_field::Period {}
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("aria-invalid=\"true\"") && html.contains("role=\"alert\""));
    assert!(html.contains("<fieldset") && html.contains("<legend"));
    assert!(html.contains("role=\"spinbutton\"") && html.contains("aria-valuenow=\"12\""));
    assert!(html.contains("inputmode=\"numeric\"") && !html.contains("maxlength=\"1\""));
    assert!(html.contains("role=\"radiogroup\"") && html.contains("aria-checked=\"true\""));
    assert!(
        html.contains("type=\"search\"") && html.contains("data-slot=\"search-field-dropdown\"")
    );
    assert!(html.contains("data-slot=\"time-field\"") && html.contains("PM"));
}
