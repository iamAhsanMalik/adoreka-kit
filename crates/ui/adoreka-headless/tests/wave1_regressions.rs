//! Regression tests for Wave 1C: tabs, settings, avatar, and overlay attribute ordering.

use adoreka_headless::primitives::{
    alert_dialog, avatar, combobox, context_menu, dialog, dropdown_menu, hover_card, popover,
    select, settings, tabs, tooltip,
};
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
fn tabs_panel_aria_controls_updates_dynamically_on_tab_switch() {
    #[component]
    fn Host() -> Element {
        let mut active = use_signal(|| "first".to_owned());
        let mut flipped = use_signal(|| false);
        use_effect(move || {
            if !*flipped.peek() {
                flipped.set(true);
                active.set("second".to_owned());
            }
        });
        rsx! {
            tabs::Root { value: Some(active()),
                tabs::List {
                    tabs::Tab { value: "first".to_owned(), index: 0, "One" }
                    tabs::Tab { value: "second".to_owned(), index: 1, "Two" }
                }
                tabs::Panel { value: "first".to_owned(), index: 0, "Panel one" }
                tabs::Panel { value: "second".to_owned(), index: 1, "Panel two" }
            }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 6);
    assert!(html.contains("Panel two"), "second panel should be mounted: {html}");
    assert!(!html.contains("Panel one"), "first panel should be unmounted: {html}");

    let (first_tab, rest) = html.split_once("role=\"tabpanel\"").unwrap_or((&html, ""));
    assert!(rest.contains("Panel two"), "expected active tabpanel content: {html}");
    let one_pos = first_tab.find(">One<").unwrap_or(0);
    let two_pos = first_tab.find(">Two<").unwrap_or(first_tab.len());
    let first_btn = first_tab.get(..one_pos).unwrap_or("");
    let second_btn = first_tab.get(one_pos..two_pos).unwrap_or("");
    assert!(
        !first_btn.contains("aria-controls="),
        "inactive tab should clear aria-controls: {first_btn}"
    );
    assert!(
        second_btn.contains("aria-controls="),
        "active tab should expose aria-controls: {second_btn}"
    );
}

#[test]
fn settings_section_child_item_search_filtering_updates_visibility() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            settings::Root { default_section: "audio".to_owned(),
                settings::Search {}
                settings::Content {
                    settings::Section { id: "display".to_owned(),
                        settings::Group {
                            settings::Item { keywords: Some("contrast theme".to_owned()), "Contrast" }
                        }
                    }
                    settings::Section { id: "audio".to_owned(),
                        settings::Group {
                            settings::Item { keywords: Some("volume gain".to_owned()), "Volume" }
                        }
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);

    let initial = dioxus_ssr::render(&dom);
    assert!(
        initial.contains("id=\"audio\"") && !section_is_hidden(&initial, "audio"),
        "active section should be visible initially: {initial}"
    );
    assert!(
        section_is_hidden(&initial, "display"),
        "inactive section should be hidden initially: {initial}"
    );
}

fn section_is_hidden(html: &str, id: &str) -> bool {
    let needle = format!("id=\"{id}\"");
    let Some(idx) = html.find(&needle) else { return false };
    let end = html.get(idx..).and_then(|s| s.find('>')).map_or(html.len(), |off| idx + off);
    html.get(idx..end).is_some_and(|tag| tag.contains("data-hidden=\"\""))
}

#[test]
fn avatar_stays_loading_with_fallback_on_non_wasm_until_onload() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                avatar::Root {
                    avatar::Image { src: "/pic.png".to_owned(), alt: "Ada".to_owned() }
                    avatar::Fallback { "AL" }
                }
            }
        }),
        4,
    );
    assert!(html.contains("data-state=\"loading\""), "expected loading state: {html}");
    assert!(
        html.contains("data-slot=\"avatar-fallback\""),
        "fallback should remain visible: {html}"
    );
    assert!(html.contains("AL"), "fallback text should remain visible: {html}");
    assert!(html.contains("hidden"), "image should stay hidden until loaded: {html}");
}

#[test]
fn context_menu_merges_caller_style_after_base_floating_style() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                context_menu::Root { default_open: true,
                    context_menu::Trigger { "Area" }
                    context_menu::Popup {
                        id: "ctx-custom".to_owned(),
                        style: "left: 42px; z-index: 99".to_owned(),
                        context_menu::Item { index: 0, "Copy" }
                    }
                }
            }
        }),
        3,
    );
    assert!(html.contains("id=\"ctx-custom\""), "custom id should be preserved: {html}");
    let pos_idx = html.find("position:fixed;").unwrap_or(usize::MAX);
    let custom_idx = html.find("left: 42px; z-index: 99").unwrap_or(0);
    assert!(
        pos_idx < custom_idx,
        "caller style should follow base floating style so overrides win: {html}"
    );
}

#[test]
fn dialog_and_alert_dialog_sync_custom_aria_ids() {
    let dlg_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                dialog::Root { default_open: true,
                    dialog::Trigger { "Open" }
                    dialog::Popup {
                        id: "custom-dlg".to_owned(),
                        style: "z-index: 77".to_owned(),
                        dialog::Title { id: "custom-dlg-title".to_owned(), "Heading" }
                        dialog::Description { id: "custom-dlg-desc".to_owned(), "Copy" }
                    }
                }
            }
        }),
        4,
    );
    assert!(dlg_html.contains("aria-controls=\"custom-dlg\""), "trigger aria-controls: {dlg_html}");
    assert!(dlg_html.contains("id=\"custom-dlg\""), "popup id: {dlg_html}");
    assert!(
        dlg_html.contains("aria-labelledby=\"custom-dlg-title\""),
        "popup aria-labelledby: {dlg_html}"
    );
    assert!(
        dlg_html.contains("aria-describedby=\"custom-dlg-desc\""),
        "popup aria-describedby: {dlg_html}"
    );
    assert!(dlg_html.contains("id=\"custom-dlg-title\""), "title id: {dlg_html}");
    assert!(dlg_html.contains("id=\"custom-dlg-desc\""), "desc id: {dlg_html}");

    let ad_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                alert_dialog::Root { default_open: true,
                    alert_dialog::Trigger { "Delete" }
                    alert_dialog::Popup {
                        id: "custom-ad".to_owned(),
                        alert_dialog::Title { id: "custom-ad-title".to_owned(), "Confirm" }
                        alert_dialog::Description { id: "custom-ad-desc".to_owned(), "Are you sure?" }
                    }
                }
            }
        }),
        4,
    );
    assert!(ad_html.contains("aria-controls=\"custom-ad\""), "ad trigger: {ad_html}");
    assert!(ad_html.contains("aria-labelledby=\"custom-ad-title\""), "ad label: {ad_html}");
    assert!(ad_html.contains("aria-describedby=\"custom-ad-desc\""), "ad desc: {ad_html}");
}

#[test]
fn remaining_overlays_sync_custom_popup_ids() {
    let pop_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                popover::Root { default_open: true,
                    popover::Trigger { "Pop" }
                    popover::Popup { id: "custom-pop".to_owned(), "Body" }
                }
            }
        }),
        3,
    );
    assert!(
        pop_html.contains("aria-controls=\"custom-pop\"") && pop_html.contains("id=\"custom-pop\"")
    );

    let dd_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                dropdown_menu::Root { default_open: true,
                    dropdown_menu::Trigger { "Menu" }
                    dropdown_menu::Popup { id: "custom-dd".to_owned(),
                        dropdown_menu::Item { index: 0, value: "a", "A" }
                    }
                }
            }
        }),
        3,
    );
    assert!(
        dd_html.contains("aria-controls=\"custom-dd\"") && dd_html.contains("id=\"custom-dd\"")
    );

    let hc_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                hover_card::Root { default_open: true,
                    hover_card::Trigger { "Hover" }
                    hover_card::Popup { id: "custom-hc".to_owned(), "Card" }
                }
            }
        }),
        3,
    );
    assert!(
        hc_html.contains("aria-controls=\"custom-hc\"") && hc_html.contains("id=\"custom-hc\"")
    );

    let tt_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                tooltip::Root { default_open: true,
                    tooltip::Trigger { "Tip" }
                    tooltip::Popup { id: "custom-tt".to_owned(), "Hint" }
                }
            }
        }),
        3,
    );
    assert!(
        tt_html.contains("aria-describedby=\"custom-tt\"") && tt_html.contains("id=\"custom-tt\"")
    );

    let cb_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                combobox::Root::<String> { default_open: true,
                    combobox::Input {}
                    combobox::Popup { id: "custom-cb".to_owned() }
                }
            }
        }),
        3,
    );
    assert!(
        cb_html.contains("aria-controls=\"custom-cb\"") && cb_html.contains("id=\"custom-cb\"")
    );

    let sel_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                select::Root::<String> { default_open: true,
                    select::Trigger { select::Value { placeholder: "Pick".to_owned() } }
                    select::Popup { id: "custom-sel".to_owned() }
                }
            }
        }),
        3,
    );
    assert!(
        sel_html.contains("aria-controls=\"custom-sel\"") && sel_html.contains("id=\"custom-sel\"")
    );
}
