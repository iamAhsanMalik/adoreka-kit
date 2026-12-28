//! PR #60 Group B regression tests for overlays and menu primitives.

use std::cell::RefCell;

use adoreka_headless::primitives::{
    alert_dialog, context_menu, dialog, drawer, dropdown_menu, hover_card, menubar, navbar,
    popover, tooltip,
};
use dioxus::prelude::*;
use dioxus_vdom::{AttributeValue, NoOpMutations};

fn render_ticks(app: fn() -> Element, ticks: usize) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    for _ in 0..ticks {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

fn open_tag_at<'a>(html: &'a str, needle: &str) -> &'a str {
    let Some(pos) = html.find(needle) else {
        return "";
    };
    let start = html.get(..pos).and_then(|s| s.rfind('<')).unwrap_or(pos);
    let rest = html.get(start..).unwrap_or("");
    let end = rest.find('>').unwrap_or(rest.len());
    rest.get(..end).unwrap_or("")
}

#[test]
fn closed_overlay_and_menu_triggers_omit_dangling_aria_controls() {
    fn closed_app() -> Element {
        rsx! {
            alert_dialog::Root { open: None,
                alert_dialog::Trigger { "Alert" }
                alert_dialog::Popup { "Confirm?" }
            }
            dialog::Root { open: None,
                dialog::Trigger { "Dialog" }
                dialog::Popup { "Body" }
            }
            drawer::Root { open: None,
                drawer::Trigger { "Drawer" }
                drawer::Popup { "Sheet" }
            }
            popover::Root { open: None,
                popover::Trigger { "Popover" }
                popover::Popup { "Info" }
            }
            dropdown_menu::Root { open: None,
                dropdown_menu::Trigger { "Dropdown" }
                dropdown_menu::Popup { auto_position: false,
                    dropdown_menu::Item::<&'static str> { index: 0, value: "a", "One" }
                }
            }
            menubar::Root {
                menubar::Menu { index: 0,
                    menubar::Trigger { "File" }
                    menubar::Popup { menubar::Item { "New" } }
                }
            }
            navbar::Root {
                navbar::Nav { index: 0,
                    navbar::Trigger { "Docs" }
                    navbar::Popup {
                        navbar::Item { href: "#intro".to_string(), "Intro" }
                    }
                }
            }
        }
    }

    let html = render_ticks(closed_app, 3);
    assert!(
        !html.contains("aria-controls="),
        "closed triggers must not emit dangling aria-controls: {html}"
    );
}

#[test]
fn open_overlay_and_menu_triggers_emit_matching_aria_controls() {
    fn open_overlays_app() -> Element {
        rsx! {
            alert_dialog::Root { open: None, default_open: true,
                alert_dialog::Trigger { "Alert" }
                alert_dialog::Backdrop {}
                alert_dialog::Popup { id: "ad-pop", "Confirm?" }
            }
            dialog::Root { open: None, default_open: true,
                dialog::Trigger { "Dialog" }
                dialog::Backdrop {}
                dialog::Popup { id: "dlg-pop", "Body" }
            }
            drawer::Root { open: None, default_open: true,
                drawer::Trigger { "Drawer" }
                drawer::Backdrop {}
                drawer::Popup { id: "drw-pop", "Sheet" }
            }
            popover::Root { open: None, default_open: true,
                popover::Trigger { "Popover" }
                popover::Popup { id: "pop-pop", auto_position: false, "Info" }
            }
            dropdown_menu::Root { open: None, default_open: true,
                dropdown_menu::Trigger { id: "dd-trig", "Dropdown" }
                dropdown_menu::Popup { id: "dd-pop", auto_position: false,
                    dropdown_menu::Item::<&'static str> { index: 0, value: "a", "One" }
                }
            }
        }
    }

    let html = render_ticks(open_overlays_app, 10);
    for id in ["ad-pop", "dlg-pop", "drw-pop", "pop-pop", "dd-pop"] {
        let needle = format!(r#"aria-controls="{id}""#);
        assert!(html.contains(&needle), "open trigger missing {needle}: {html}");
    }
    assert!(
        html.contains(r#"data-slot="drawer-backdrop""#) && html.contains("data-open"),
        "drawer backdrop missing data-open: {html}"
    );
    assert!(
        html.contains(r#"data-slot="drawer-popup""#) && html.contains(r#"aria-modal="true""#),
        "drawer popup should default to modal: {html}"
    );
    assert!(
        html.contains(r#"aria-labelledby="dd-trig""#),
        "dropdown popup missing aria-labelledby pointing to trigger: {html}"
    );
}

#[test]
fn menubar_root_omits_tabindex_and_navbar_emits_consistent_item_aria() {
    fn bars_app() -> Element {
        rsx! {
            menubar::Root { id: "mb-root",
                menubar::Menu { index: 0,
                    menubar::Trigger { "File" }
                    menubar::Popup { id: "mb-pop",
                        menubar::Item { "New" }
                        menubar::Item { "Open" }
                    }
                }
            }
            navbar::Root { id: "nb-root",
                navbar::Nav { index: 0,
                    navbar::Trigger { "Guides" }
                    navbar::Popup { id: "nb-pop",
                        navbar::Item { href: "#intro".to_string(), "Intro" }
                    }
                }
                navbar::Item { id: "nb-link-dis", href: "#a".to_string(), disabled: true, "Link" }
                navbar::Item { id: "nb-btn-dis", disabled: true, "Button" }
                navbar::Item { id: "nb-link-on", href: "#b".to_string(), current: true, "Active" }
            }
        }
    }

    let html = render_ticks(bars_app, 3);
    assert!(html.contains(r#"id="mb-root""#), "menubar root explicit id missing: {html}");
    let mb_tag = open_tag_at(&html, r#"data-slot="menubar""#);
    assert!(
        !mb_tag.contains(r#"tabindex="0""#),
        "menubar root must not set tabindex=0 (prevents Shift+Tab trap): {mb_tag}"
    );
    assert!(html.contains(r#"id="nb-root""#), "navbar root explicit id missing: {html}");
    assert!(html.contains(r#"aria-current="page""#), "navbar active link aria-current missing");
    assert!(
        open_tag_at(&html, r#"id="nb-link-dis""#).contains(r#"data-disabled="true""#),
        "disabled navbar link missing data-disabled=true: {html}"
    );
    assert!(
        open_tag_at(&html, r#"id="nb-btn-dis""#).contains(r#"data-disabled="true""#),
        "disabled navbar button missing data-disabled=true: {html}"
    );
    assert!(
        open_tag_at(&html, r#"id="nb-link-on""#).contains(r#"data-disabled="false""#),
        "enabled navbar link missing data-disabled=false: {html}"
    );
}

#[test]
fn tooltip_as_trigger_receives_live_event_listeners() {
    thread_local! {
        static SEEN: RefCell<Vec<(&'static str, bool)>> = const { RefCell::new(Vec::new()) };
    }
    fn app() -> Element {
        let render = Callback::new(|attrs: Vec<Attribute>| {
            SEEN.with(|s| {
                *s.borrow_mut() = attrs
                    .iter()
                    .map(|a| (a.name, matches!(a.value, AttributeValue::Listener(_))))
                    .collect();
            });
            rsx! {
                a { href: "#info", ..attrs, "Info" }
            }
        });
        rsx! {
            tooltip::Root { open: None, default_open: true,
                tooltip::Trigger { r#as: Some(render), "Ignored" }
                tooltip::Popup { id: "tip-pop", auto_position: false, "Helpful tip" }
            }
        }
    }

    SEEN.with(|s| s.borrow_mut().clear());
    let html = render_ticks(app, 2);
    assert!(html.contains(r##"href="#info""##), "custom tooltip trigger missing: {html}");
    SEEN.with(|s| {
        let entries = s.borrow();
        for ev in ["onpointerenter", "onpointerleave", "onfocus", "onblur"] {
            assert!(
                entries.iter().any(|(name, is_listener)| *name == ev && *is_listener),
                "missing listener attribute {ev} in {entries:?}"
            );
        }
        #[cfg(not(target_arch = "wasm32"))]
        assert!(
            entries.iter().any(|(name, is_listener)| *name == "onkeydown" && *is_listener),
            "missing Escape onkeydown listener in {entries:?}"
        );
    });
}

#[test]
fn popover_modal_tabindex_and_explicit_ids_sync() {
    fn app() -> Element {
        rsx! {
            popover::Root { id: "pop-modal-root", open: None, default_open: true, is_modal: true,
                popover::Trigger { "Modal Pop" }
                popover::Popup { id: "pop-modal-box", auto_position: false, "Content" }
            }
            popover::Root { id: "pop-plain-root", open: None, default_open: true,
                popover::Trigger { "Plain Pop" }
                popover::Popup { id: "pop-plain-box", auto_position: false, "Content" }
            }
            hover_card::Root { open: None, default_open: true,
                hover_card::Trigger { id: "hc-trig", "Card" }
                hover_card::Popup { id: "hc-pop", auto_position: false, "Details" }
            }
            context_menu::Root { id: "cm-root", open: None, default_open: true,
                context_menu::Trigger { id: "cm-trig", "Area" }
                context_menu::Popup { id: "cm-pop",
                    context_menu::Item { index: 0, "Copy" }
                }
            }
        }
    }

    let html = render_ticks(app, 3);
    assert!(html.contains(r#"id="pop-modal-root""#), "popover root id missing: {html}");
    let modal_tag = open_tag_at(&html, r#"id="pop-modal-box""#);
    assert!(modal_tag.contains(r#"tabindex="-1""#), "modal popover popup missing tabindex=-1");
    let plain_tag = open_tag_at(&html, r#"id="pop-plain-box""#);
    assert!(
        !plain_tag.contains(r#"tabindex="-1""#),
        "non-modal popover popup should not force tabindex=-1: {plain_tag}"
    );
    assert!(html.contains(r#"id="hc-trig""#), "hover_card trigger explicit id missing: {html}");
    assert!(html.contains(r#"id="cm-root""#), "context_menu root explicit id missing: {html}");
    assert!(html.contains(r#"id="cm-trig""#), "context_menu trigger explicit id missing: {html}");
}
