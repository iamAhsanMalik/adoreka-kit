//! Wave 2B SSR and `VirtualDom` verification tests for selection and input primitives.

use adoreka_headless::primitives::color_picker::HsvColor;
use adoreka_headless::primitives::{color_picker, combobox, listbox, select, slider, tag_group};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_after_ticks(mut dom: VirtualDom, ticks: usize) -> String {
    dom.rebuild_in_place();
    for _ in 0..ticks {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn combobox_renders_div_option_and_guards_activedescendant() {
    let closed_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                combobox::Root::<String> { default_open: false,
                    combobox::Input { placeholder: "Search" }
                    combobox::Popup { auto_position: false,
                        combobox::Item::<String> { index: 0, value: "Rust".to_owned(), "Rust" }
                    }
                }
            }
        }),
        3,
    );
    assert!(
        !closed_html.contains("aria-activedescendant"),
        "closed combobox must not emit dangling aria-activedescendant: {closed_html}"
    );

    let open_empty_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                combobox::Root::<String> { default_open: true,
                    combobox::Input { placeholder: "Search" }
                    combobox::Popup { auto_position: false,
                        combobox::Item::<String> {
                            index: 0,
                            value: "Rust".to_owned(),
                            disabled: true,
                            "Rust"
                        }
                        combobox::Empty { "No matches" }
                    }
                }
            }
        }),
        4,
    );
    assert!(
        !open_empty_html.contains("aria-activedescendant"),
        "disabled-only combobox must not emit dangling aria-activedescendant: {open_empty_html}"
    );
    assert!(
        open_empty_html.contains("<div ") && open_empty_html.contains("role=\"option\""),
        "combobox option should render as div[role=option]: {open_empty_html}"
    );
    assert!(
        !open_empty_html.contains("<button") || !open_empty_html.contains("combobox-item"),
        "combobox option should not be a native button: {open_empty_html}"
    );

    let open_matched_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                combobox::Root::<String> { default_open: true,
                    combobox::Input { placeholder: "Search" }
                    combobox::Popup { auto_position: false,
                        combobox::Item::<String> { index: 0, value: "Rust".to_owned(), "Rust" }
                    }
                }
            }
        }),
        4,
    );
    assert!(
        open_matched_html.contains("aria-activedescendant=\""),
        "open matched combobox should emit aria-activedescendant: {open_matched_html}"
    );
    assert!(
        open_matched_html.contains("-opt-0\""),
        "aria-activedescendant should target matched option id: {open_matched_html}"
    );
}

#[test]
fn select_popup_is_focusable_and_unmounts_cleanly() {
    #[component]
    fn Host() -> Element {
        let mut open = use_signal(|| true);
        let mut toggled = use_signal(|| false);
        use_effect(move || {
            if !*toggled.peek() {
                toggled.set(true);
                open.set(false);
            }
        });
        rsx! {
            select::Root::<String> { open: Some(open()),
                select::Trigger { select::Value { placeholder: "Pick".to_owned() } }
                select::Popup { auto_position: false,
                    select::Item::<String> { index: 0, value: "apple".to_owned(), "Apple" }
                    select::Item::<String> {
                        index: 1,
                        value: "banana".to_owned(),
                        disabled: true,
                        "Banana"
                    }
                }
            }
        }
    }

    let open_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                select::Root::<String> { default_open: true,
                    select::Trigger { select::Value { placeholder: "Pick".to_owned() } }
                    select::Popup { auto_position: false,
                        select::Item::<String> { index: 0, value: "apple".to_owned(), "Apple" }
                    }
                }
            }
        }),
        3,
    );
    assert!(
        open_html.contains("role=\"listbox\"") && open_html.contains("tabindex=\"-1\""),
        "select popup should be focusable with tabindex=-1: {open_html}"
    );

    let closed_html = render_after_ticks(VirtualDom::new(Host), 6);
    assert!(
        !closed_html.contains("role=\"listbox\""),
        "select popup should unmount cleanly after close: {closed_html}"
    );
}

#[test]
fn slider_controlled_range_updates_reactively_and_merges_styles() {
    #[component]
    fn Host() -> Element {
        let mut pair = use_signal(|| (20.0_f64, 60.0_f64));
        let mut updated = use_signal(|| false);
        use_effect(move || {
            if !*updated.peek() {
                updated.set(true);
                pair.set((35.0, 85.0));
            }
        });
        rsx! {
            slider::Range { value: Some(pair()), min: 0.0, max: 100.0,
                slider::Track {
                    slider::Indicator { style: "background: teal;" }
                    slider::Thumb { index: 0, aria_label: Some("Min".to_owned()) }
                    slider::Thumb { index: 1, aria_label: Some("Max".to_owned()) }
                }
            }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 4);
    assert!(html.contains("aria-valuenow=\"35\""), "expected controlled low thumb 35: {html}");
    assert!(html.contains("aria-valuenow=\"85\""), "expected controlled high thumb 85: {html}");
    assert!(
        html.contains("left: 35%; width: 50%; background: teal;"),
        "expected caller style merged after indicator style: {html}"
    );
}

#[test]
fn color_picker_hue_max_359_and_merges_caller_attrs() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                color_picker::Root {
                    value: Some(HsvColor::new(359.0, 1.0, 1.0)),
                    color_picker::Area {
                        id: "custom-area".to_owned(),
                        style: "border: 1px solid red;".to_owned(),
                        color_picker::Thumb { style: "width: 12px;".to_owned() }
                    }
                    color_picker::HueSlider { id: "custom-hue".to_owned() }
                    color_picker::Swatch { style: "width: 20px;".to_owned() }
                }
            }
        }),
        3,
    );
    assert!(
        html.contains("aria-valuemax=\"359\""),
        "hue slider aria-valuemax should be 359: {html}"
    );
    assert!(
        html.contains("aria-valuenow=\"359\""),
        "hue slider should hold 359 without wrapping to 0: {html}"
    );
    assert!(html.contains("id=\"custom-area\""), "area should preserve custom id: {html}");
    assert!(html.contains("id=\"custom-hue\""), "hue slider should preserve custom id: {html}");
    assert!(
        html.contains("background-color: hsl(359, 100%, 50%); border: 1px solid red;"),
        "area should merge caller style after base style: {html}"
    );
    assert!(html.contains("width: 12px;"), "thumb should preserve merged caller style: {html}");
    assert!(html.contains("width: 20px;"), "swatch should preserve merged caller style: {html}");
}

#[test]
fn tag_group_guards_aria_labelledby_and_tracks_items_safely() {
    let unlabeled_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                tag_group::Root::<String> {
                    tag_group::List {
                        tag_group::Item::<String> { index: 0, value: "rust".to_owned(), "Rust" }
                        tag_group::Empty { "No tags" }
                    }
                }
            }
        }),
        4,
    );
    assert!(
        !unlabeled_html.contains("aria-labelledby"),
        "tag group without Label must not emit dangling aria-labelledby: {unlabeled_html}"
    );
    assert!(
        !unlabeled_html.contains("No tags"),
        "tag group with mounted item should hide Empty after effect: {unlabeled_html}"
    );

    let labeled_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                tag_group::Root::<String> {
                    tag_group::Label { "Skills" }
                    tag_group::List {
                        tag_group::Empty { "No tags" }
                    }
                }
            }
        }),
        4,
    );
    assert!(
        labeled_html.contains("aria-labelledby=\""),
        "tag group with Label should emit aria-labelledby: {labeled_html}"
    );
    assert!(
        labeled_html.contains("No tags"),
        "tag group with zero items should render Empty: {labeled_html}"
    );
}

#[test]
fn tag_group_label_and_item_unmount_without_panic() {
    #[component]
    fn Host() -> Element {
        let mut show = use_signal(|| true);
        let mut flipped = use_signal(|| false);
        use_effect(move || {
            if !*flipped.peek() {
                flipped.set(true);
                show.set(false);
            }
        });
        rsx! {
            tag_group::Root::<String> {
                if show() {
                    tag_group::Label { "Dynamic" }
                }
                tag_group::List {
                    if show() {
                        tag_group::Item::<String> { index: 0, value: "a".to_owned(), "Alpha" }
                    }
                    tag_group::Empty { "Empty now" }
                }
            }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 6);
    assert!(
        !html.contains("aria-labelledby"),
        "unmounting Label should clear aria-labelledby: {html}"
    );
    assert!(html.contains("Empty now"), "unmounting last Item should reveal Empty: {html}");
}

#[test]
fn listbox_supports_controlled_value_and_roving_loop_prop() {
    #[component]
    fn Host() -> Element {
        let mut val = use_signal(|| vec!["alpha".to_owned()]);
        let mut updated = use_signal(|| false);
        use_effect(move || {
            if !*updated.peek() {
                updated.set(true);
                val.set(vec!["beta".to_owned()]);
            }
        });
        rsx! {
            listbox::Root::<String> {
                value: Some(val()),
                roving_loop: false,
                listbox::OptionItem::<String> { index: 0, value: "alpha".to_owned(), "Alpha" }
                listbox::OptionItem::<String> { index: 1, value: "beta".to_owned(), "Beta" }
            }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 4);
    assert!(html.contains("Alpha"), "expected Alpha option: {html}");
    assert!(html.contains("Beta"), "expected Beta option: {html}");
    let alpha_pos = html.find(">Alpha<").unwrap_or(0);
    let beta_pos = html.find(">Beta<").unwrap_or(html.len());
    let alpha_btn = html.get(..alpha_pos).unwrap_or("");
    let beta_btn = html.get(alpha_pos..beta_pos).unwrap_or("");
    assert!(
        alpha_btn.contains("aria-selected=\"false\""),
        "controlled update should deselect Alpha: {alpha_btn}"
    );
    assert!(
        beta_btn.contains("aria-selected=\"true\""),
        "controlled update should select Beta: {beta_btn}"
    );
}
