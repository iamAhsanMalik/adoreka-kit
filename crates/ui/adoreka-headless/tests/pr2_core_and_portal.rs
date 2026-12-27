//! Regression tests for PR 2 core engine and Portal rebuild.

use adoreka_headless::core::{use_roving_state, use_unique_id};
use adoreka_headless::primitives::portal::{PortalIn, PortalOut, use_portal};
use dioxus::prelude::*;
use dioxus_vdom::NoOpMutations;

#[test]
fn use_unique_id_is_deterministic_per_virtual_dom_tree() {
    fn render_ids() -> String {
        dioxus_ssr::render_element(rsx! {
            IdPair {}
        })
    }

    #[component]
    fn IdPair() -> Element {
        let a = use_unique_id();
        let b = use_unique_id();
        rsx! { div { "data-a": "{a}", "data-b": "{b}" } }
    }

    let first = render_ids();
    let second = render_ids();
    assert_eq!(first, second);
    assert!(first.contains("data-a=\"adk-1\""));
    assert!(first.contains("data-b=\"adk-2\""));
}

#[test]
fn portal_renders_synchronously_during_ssr_frame_one() {
    #[component]
    fn PortalSsrDemo() -> Element {
        let portal = use_portal();
        rsx! {
            div {
                PortalIn { portal, span { "portaled-ssr-text" } }
                div { id: "host", PortalOut { portal } }
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { PortalSsrDemo {} });
    assert!(html.contains("portaled-ssr-text"), "expected PortalOut to render on SSR: {html}");
}

#[test]
fn roving_is_tab_stop_skips_disabled_item_zero() {
    #[component]
    fn RovingDisabledZero() -> Element {
        let roving = use_roving_state(0);
        roving.sync_items(vec![
            ("item-0".into(), true),
            ("item-1".into(), false),
            ("item-2".into(), false),
        ]);
        let t0 = roving.is_tab_stop(0);
        let t1 = roving.is_tab_stop(1);
        rsx! { div { "data-t0": "{t0}", "data-t1": "{t1}" } }
    }

    let mut dom = VirtualDom::new(RovingDisabledZero);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    dom.render_immediate(&mut NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("data-t0=\"false\""), "disabled item 0 must not be tab stop: {html}");
    assert!(html.contains("data-t1=\"true\""), "first enabled item 1 must be tab stop: {html}");
}
