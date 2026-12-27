//! SSR, WAI-ARIA, and core utility tests for `adoreka-headless`.

use std::collections::HashSet;

use adoreka_headless::prelude::*;
use dioxus::prelude::*;
use dioxus_ssr::render_element;
use dioxus_vdom::AttributeValue;

fn attr(name: &'static str, value: &str) -> Attribute {
    Attribute::new(name, value.to_string(), None, false)
}

fn attr_volatile(
    name: &'static str,
    value: &str,
    ns: Option<&'static str>,
    volatile: bool,
) -> Attribute {
    Attribute::new(name, value.to_string(), ns, volatile)
}

fn find_attr<'a>(attrs: &'a [Attribute], name: &str) -> Option<&'a str> {
    attrs.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        AttributeValue::Text(s) => Some(s.as_str()),
        _ => None,
    })
}

#[test]
fn merge_attributes_empty_and_single() {
    assert_eq!(merge_attributes(vec![]), [] as [Attribute; 0]);
    let single = merge_attributes(vec![vec![attr("id", "a")]]);
    assert_eq!(single.len(), 1);
    assert_eq!(find_attr(&single, "id"), Some("a"));
}

#[test]
fn merge_attributes_concatenates_classes() {
    let merged = merge_attributes(vec![vec![attr("class", "btn")], vec![attr("class", "primary")]]);
    assert_eq!(find_attr(&merged, "class"), Some("btn primary"));
}

#[test]
fn merge_attributes_deduplicates_empty_classes() {
    let merged = merge_attributes(vec![vec![attr("class", "")], vec![attr("class", "active")]]);
    assert_eq!(find_attr(&merged, "class"), Some("active"));
}

#[test]
fn merge_attributes_concatenates_style() {
    let merged = merge_attributes(vec![
        vec![attr("style", "color: red")],
        vec![attr("style", "background: blue")],
    ]);
    assert_eq!(find_attr(&merged, "style"), Some("color: red; background: blue"));
}

#[test]
fn merge_attributes_preserves_volatility_for_classes() {
    let merged = merge_attributes(vec![
        vec![attr_volatile("class", "base", None, true)],
        vec![attr_volatile("class", "extra", None, false)],
    ]);
    assert_eq!(find_attr(&merged, "class"), Some("base extra"));
    assert!(merged[0].volatile);
}

#[test]
fn merge_attributes_last_writer_wins_for_scalars() {
    let merged = merge_attributes(vec![
        vec![attr("id", "first"), attr("role", "button")],
        vec![attr("id", "second")],
    ]);
    assert_eq!(find_attr(&merged, "id"), Some("second"));
    assert_eq!(find_attr(&merged, "role"), Some("button"));
}

#[test]
fn merge_attributes_merges_multiple_layers() {
    let merged = merge_attributes(vec![
        vec![attr("class", "a"), attr("data-x", "1")],
        vec![attr("class", "b"), attr("data-y", "2")],
        vec![attr("class", "c"), attr("data-x", "3")],
    ]);
    assert_eq!(find_attr(&merged, "class"), Some("a b c"));
    assert_eq!(find_attr(&merged, "data-x"), Some("3"));
    assert_eq!(find_attr(&merged, "data-y"), Some("2"));
}

#[test]
fn merge_attributes_preserves_aria_attributes() {
    let merged = merge_attributes(vec![
        vec![attr("aria-expanded", "false")],
        vec![attr("aria-expanded", "true"), attr("aria-controls", "panel-1")],
    ]);
    assert_eq!(find_attr(&merged, "aria-expanded"), Some("true"));
    assert_eq!(find_attr(&merged, "aria-controls"), Some("panel-1"));
}

#[test]
fn merge_attributes_keeps_distinct_namespaces() {
    let merged = merge_attributes(vec![
        vec![attr_volatile("href", "#a", None, false)],
        vec![attr_volatile("href", "#b", Some("xlink"), false)],
    ]);
    assert_eq!(merged.len(), 2);
}

#[test]
fn merge_attributes_handles_empty_inner_lists() {
    let merged = merge_attributes(vec![vec![], vec![attr("data-slot", "x")], vec![]]);
    assert_eq!(merged.len(), 1);
    assert_eq!(find_attr(&merged, "data-slot"), Some("x"));
}

#[test]
fn clamp_point_keeps_coordinates_inside_viewport() {
    assert_eq!(clamp_point_to_viewport(900, 700, 200.0, 100.0, 960.0, 720.0, 16), (744, 604));
    assert_eq!(clamp_point_to_viewport(-20, -5, 200.0, 100.0, 960.0, 720.0, 12), (12, 12));
}

#[test]
fn roving_next_index_wraps_and_clamps() {
    assert_eq!(roving_next_index(0, 0, 1, true), 0);
    assert_eq!(roving_next_index(2, 3, 1, true), 0);
    assert_eq!(roving_next_index(0, 3, -1, true), 2);
    assert_eq!(roving_next_index(2, 3, 1, false), 2);
    assert_eq!(roving_next_index(0, 3, -1, false), 0);
    assert_eq!(roving_next_index(1, 3, 0, true), 1);
}

#[test]
fn ssr_static_and_feedback_primitives() {
    #[component]
    fn App() -> Element {
        rsx! {
            label::Root { html_for: "email".to_string(), required: true, "Email" }
            separator::Root { horizontal: false }
            separator::Root { decorative: true }
            aspect_ratio::Root { ratio: 16.0 / 9.0, "Media" }
            kbd::Group { kbd::Root { "Ctrl" } kbd::Root { "K" } }
            spinner::Root { label: "Fetching".to_string() }
            alert::Root {
                variant: AlertVariant::Destructive,
                alert::Title { "Error" }
                alert::Description { "Something failed" }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("for=\"email\"") && html.contains("data-required=\"true\""));
    assert!(html.contains("role=\"separator\"") && html.contains("aria-orientation=\"vertical\""));
    assert!(html.contains("role=\"none\""));
    assert!(html.contains("data-slot=\"aspect-ratio\""));
    assert!(html.contains("data-slot=\"kbd-group\"") && html.contains("<kbd"));
    assert!(html.contains("role=\"status\"") && html.contains("aria-label=\"Fetching\""));
    assert!(html.contains("role=\"alert\"") && html.contains("data-variant=\"destructive\""));
}

#[test]
fn ssr_progress_meter_and_avatar() {
    #[component]
    fn App() -> Element {
        rsx! {
            progress::Root { value: Some(40.0), max: 100.0, progress::Indicator {} }
            meter::Root {
                value: 75.0,
                meter::Label { "Disk" }
                meter::Value {}
                meter::Track { meter::Indicator {} }
            }
            avatar::Root {
                avatar::Image { src: "/pic.png".to_string(), alt: "User".to_string() }
                avatar::Fallback { "AM" }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("role=\"progressbar\"") && html.contains("aria-valuenow=\"40\""));
    assert!(html.contains("role=\"meter\"") && html.contains("aria-valuenow=\"75\""));
    assert!(html.contains("data-slot=\"avatar\"") && html.contains("alt=\"User\""));
    assert!(html.contains("AM"));
}

#[test]
fn ssr_selection_primitives() {
    #[component]
    fn App() -> Element {
        let mut initial = HashSet::new();
        initial.insert(1);
        rsx! {
            checkbox::Root {
                checked: Some(CheckboxState::Indeterminate),
                checkbox::Indicator { "-" }
            }
            switch::Root { checked: Some(true), switch::Thumb {} }
            toggle::Root { pressed: Some(true), "Bold" }
            toggle_group::Root {
                pressed: None,
                default_pressed: initial,
                toggle_group::Item { index: 0, "Left" }
                toggle_group::Item { index: 1, "Center" }
            }
            radio_group::Root {
                value: None,
                default_value: "b".to_string(),
                radio_group::Item { index: 0, value: "a".to_string(), "A" }
                radio_group::Item { index: 1, value: "b".to_string(), "B" }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("role=\"checkbox\"") && html.contains("aria-checked=\"mixed\""));
    assert!(html.contains("role=\"switch\"") && html.contains("aria-checked=\"true\""));
    assert!(html.contains("aria-pressed=\"true\""));
    assert!(html.contains("data-slot=\"toggle-group\""));
    assert!(html.contains("role=\"radiogroup\"") && html.contains("role=\"radio\""));
}

#[test]
fn ssr_disclosure_and_tabs_primitives() {
    #[component]
    fn App() -> Element {
        rsx! {
            collapsible::Root {
                open: None,
                default_open: true,
                collapsible::Trigger { "Toggle" }
                collapsible::Content { "Details" }
            }
            accordion::Root {
                accordion::Item {
                    index: 0,
                    default_open: true,
                    accordion::Header { accordion::Trigger { "Q1" } }
                    accordion::Content { "A1" }
                }
            }
            tabs::Root {
                value: None,
                default_value: "one".to_string(),
                tabs::List {
                    tabs::Tab { value: "one".to_string(), index: 0, "One" }
                    tabs::Tab { value: "two".to_string(), index: 1, "Two" }
                }
                tabs::Panel { value: "one".to_string(), index: 0, "Panel 1" }
                tabs::Panel { value: "two".to_string(), index: 1, "Panel 2" }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("aria-expanded=\"true\"") && html.contains("Details"));
    assert!(html.contains("data-slot=\"accordion\"") && html.contains("A1"));
    assert!(html.contains("role=\"tablist\"") && html.contains("role=\"tab\""));
    assert!(html.contains("aria-selected=\"true\"") && html.contains("role=\"tabpanel\""));
}

#[test]
fn ssr_overlay_primitives() {
    #[component]
    fn App() -> Element {
        rsx! {
            dialog::Root {
                open: Some(true),
                dialog::Trigger { "Open" }
                dialog::Backdrop {}
                dialog::Popup {
                    dialog::Title { "Settings" }
                    dialog::Description { "Edit preferences" }
                    dialog::Close { "Done" }
                }
            }
            alert_dialog::Root {
                open: Some(true),
                alert_dialog::Trigger { "Delete" }
                alert_dialog::Backdrop {}
                alert_dialog::Popup {
                    alert_dialog::Title { "Confirm" }
                    alert_dialog::Description { "Cannot undo" }
                    alert_dialog::Actions {
                        alert_dialog::Close { "Cancel" }
                        alert_dialog::Action { "Delete" }
                    }
                }
            }
            popover::Root {
                open: Some(true),
                popover::Trigger { "Info" }
                popover::Popup {
                    popover::Title { "Tip" }
                    popover::Description { "More context" }
                    popover::Close { "Close" }
                }
            }
            tooltip::Root {
                open: Some(true),
                tooltip::Trigger { "Hover" }
                tooltip::Popup { "Helpful note" }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("role=\"dialog\"") && html.contains("aria-modal=\"true\""));
    assert!(html.contains("Settings"));
    assert!(html.contains("role=\"alertdialog\"") && html.contains("Confirm"));
    assert!(html.contains("data-slot=\"popover-popup\"") && html.contains("More context"));
    assert!(html.contains("role=\"tooltip\"") && html.contains("Helpful note"));
}

#[test]
fn ssr_generic_select_and_combobox_non_string() {
    use adoreka_headless::{combobox, select};

    #[component]
    fn App() -> Element {
        rsx! {
            select::Root::<u32> {
                open: Some(true),
                default_value: Some(42),
                select::Trigger { select::Value { placeholder: "Pick ID" } }
                select::Popup {
                    select::Item::<u32> { index: 0, value: 42, text_value: "Forty Two".to_owned(), "Forty Two" }
                    select::Item::<u32> { index: 1, value: 99, text_value: "Ninety Nine".to_owned(), "Ninety Nine" }
                }
            }
            combobox::Root::<u32> {
                open: Some(true),
                combobox::Input { placeholder: "Search ID" }
                combobox::Popup {
                    combobox::Item::<u32> { index: 0, value: 7, text_value: "Seven".to_owned(), "Seven" }
                    combobox::Empty { "No match" }
                }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("Forty Two") && html.contains("role=\"listbox\""));
    assert!(html.contains("Seven"));
}
