//! Regression tests for Portal reactivity, `RovingState` disabled toggling, and Markdown parsing.

use adoreka_headless::core::use_roving_state;
use adoreka_headless::markdown::{self, is_safe_markdown_url, slugify_heading};
use adoreka_headless::portal::{PortalIn, PortalOut, use_portal};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

#[test]
fn portal_updates_when_children_change() {
    #[component]
    fn Host() -> Element {
        let portal = use_portal();
        let mut count = use_signal(|| 0usize);
        use_effect(move || {
            if *count.peek() == 0 {
                count.set(7);
            }
        });
        rsx! {
            PortalIn { portal, span { "val:{count}" } }
            div { id: "out", PortalOut { portal } }
        }
    }

    let mut dom = VirtualDom::new(Host);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    dom.render_immediate(&mut NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("val:7"), "expected updated portal value, got: {html}");
}

#[test]
fn roving_register_updates_when_disabled_toggles_off() {
    #[component]
    fn Host() -> Element {
        let roving = use_roving_state(0);
        let mut item1_disabled = use_signal(|| true);
        let mut did_flip = use_signal(|| false);
        let mut moved_to = use_signal(|| 99usize);
        let id0 = roving.item_id(0);
        let id1 = roving.item_id(1);
        let id2 = roving.item_id(2);
        roving.register(0, id0, false);
        roving.register(1, id1, *item1_disabled.read());
        roving.register(2, id2, false);
        use_effect(move || {
            if !*did_flip.peek() {
                did_flip.set(true);
                item1_disabled.set(false);
            }
        });
        rsx! {
            button {
                onclick: move |_| moved_to.set(roving.focus_move(0, 1, true)),
                "next:{moved_to}"
            }
        }
    }

    let mut dom = VirtualDom::new(Host);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    dom.render_immediate(&mut NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("next:99"), "unexpected initial render: {html}");

    // Also test via explicit second-render move check using a child effect.
    #[component]
    fn VerifyMove() -> Element {
        let roving = use_roving_state(0);
        let mut item1_disabled = use_signal(|| true);
        let mut step = use_signal(|| 0u8);
        let mut moved_to = use_signal(|| 99usize);
        let id0 = roving.item_id(0);
        let id1 = roving.item_id(1);
        let id2 = roving.item_id(2);
        roving.register(0, id0, false);
        roving.register(1, id1, *item1_disabled.read());
        roving.register(2, id2, false);
        use_effect(move || {
            let s = *step.read();
            if s == 0 {
                item1_disabled.set(false);
                step.set(1);
            } else if s == 1 {
                step.set(2);
            } else if s == 2 {
                moved_to.set(roving.focus_move(0, 1, true));
                step.set(3);
            }
        });
        rsx! { div { "moved:{moved_to}" } }
    }

    let mut dom2 = VirtualDom::new(VerifyMove);
    dom2.rebuild_in_place();
    for _ in 0..8 {
        dom2.render_immediate(&mut NoOpMutations);
    }
    let html2 = dioxus_ssr::render(&dom2);
    assert!(html2.contains("moved:1"), "expected item 1 enabled after toggle, got: {html2}");
}

#[test]
fn markdown_groups_consecutive_list_items_and_fixes_slug_and_protocol_relative_urls() {
    assert_eq!(slugify_heading("سلام دنیا"), "سلام-دنیا");
    assert!(!is_safe_markdown_url("//evil.example/payload"));
    assert!(is_safe_markdown_url("/docs/getting-started"));

    let src = "# سلام دنیا\n\n- alpha\n- beta\n\n[bad](//evil.example/x)\n";
    let html = dioxus_ssr::render_element(rsx! {
        markdown::Root { source: src.to_string() }
    });
    assert!(html.contains("id=\"سلام-دنیا\""), "missing Unicode heading id in: {html}");
    assert_eq!(html.matches("<ul").count(), 1, "expected a single <ul> in: {html}");
    assert_eq!(html.matches("<li").count(), 2, "expected two <li> items in: {html}");
    assert!(!html.contains("href=\"//evil.example/x\""), "protocol-relative link leaked: {html}");
}
