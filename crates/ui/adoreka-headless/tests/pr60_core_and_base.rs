//! Regression tests for PR #60 Group 60A: core roving/DOM/hooks and base primitives.

use adoreka_headless::core::{
    RovingState, roving_first_enabled, roving_last_enabled, roving_next_enabled, use_roving_state,
};
use adoreka_headless::portal::{PortalIn, PortalOut, use_portal};
use adoreka_headless::primitives::{
    accordion, avatar, collapsible, radio_group, switch, tabs, toggle_group, toolbar,
};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_ticks(mut dom: VirtualDom, ticks: usize) -> String {
    dom.rebuild_in_place();
    for _ in 0..ticks {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn roving_math_skips_disabled_clamps_and_handles_empty() {
    let lp = [false, true, true, false];
    assert_eq!(roving_next_enabled(0, &lp, 1, true), 3);
    assert_eq!(roving_next_enabled(3, &lp, 1, true), 0);
    assert_eq!(roving_next_enabled(0, &lp, -1, true), 3);
    let cl = [true, false, true, false, true];
    assert_eq!((roving_first_enabled(&cl), roving_last_enabled(&cl)), (1, 3));
    assert_eq!(roving_next_enabled(3, &cl, 1, false), 3);
    assert_eq!(roving_next_enabled(1, &cl, -1, false), 1);
    assert_eq!(roving_next_enabled(0, &[], 1, true), 0);
    assert_eq!((roving_first_enabled(&[true, true]), roving_last_enabled(&[true, true])), (0, 0));
    assert_eq!(roving_next_enabled(1, &[true, true, true], 1, true), 1);
}

#[test]
fn roving_register_token_protects_shifted_slot_on_reorder() {
    #[component]
    fn Host() -> Element {
        let roving = use_roving_state(0);
        use_context_provider(|| roving);
        let mut flipped = use_signal(|| false);
        let mut order = use_signal(|| vec!["a", "b"]);
        use_effect(move || {
            if !*flipped.peek() {
                flipped.set(true);
                order.set(vec!["b", "a"]);
            }
        });
        rsx! {
            for (idx, label) in order.read().clone().into_iter().enumerate() {
                RovingItem { key: "{label}", idx, id: format!("item-{label}") }
            }
            span { "has:{roving.has_enabled_item()} t0:{roving.is_tab_stop(0)}" }
        }
    }
    #[component]
    fn RovingItem(idx: usize, id: String) -> Element {
        use_context::<RovingState>().register(idx, id, false);
        rsx! {}
    }
    let html = render_ticks(VirtualDom::new(Host), 6);
    assert!(html.contains("has:true t0:true"), "reordered slot must stay registered: {html}");
}

#[test]
fn roving_tabbable_when_empty_and_clear_focus() {
    #[component]
    fn Host() -> Element {
        let roving = use_roving_state(0).with_tabbable_when_empty(true);
        let mut step = use_signal(|| 0usize);
        use_effect(move || {
            let cur = *step.read();
            match cur {
                0 => {
                    step.set(1);
                    roving.set_focused(1);
                }
                1 => {
                    step.set(2);
                    roving.clear_focus();
                }
                _ => {}
            }
        });
        rsx! { span { "step:{step} t0:{roving.is_tab_stop(0)} t1:{roving.is_tab_stop(1)}" } }
    }
    let html0 = render_ticks(VirtualDom::new(Host), 0);
    assert!(html0.contains("t0:true t1:true"), "empty unfocused should stay tabbable: {html0}");
    let html2 = render_ticks(VirtualDom::new(Host), 6);
    assert!(html2.contains("step:2 t0:true t1:true"), "clear_focus should restore: {html2}");
}

#[test]
fn roving_sync_items_prunes_and_tracks_changes() {
    #[component]
    fn Host() -> Element {
        let roving = use_roving_state(0);
        let mut shrunk = use_signal(|| false);
        use_effect(move || {
            if !*shrunk.peek() {
                shrunk.set(true);
            }
        });
        let entries = if *shrunk.read() {
            vec![("only".to_owned(), false)]
        } else {
            vec![("first".to_owned(), true), ("second".to_owned(), false)]
        };
        roving.sync_items(entries);
        rsx! { span { "t0:{roving.is_tab_stop(0)} t1:{roving.is_tab_stop(1)}" } }
    }
    let html = render_ticks(VirtualDom::new(Host), 4);
    assert!(html.contains("t0:true t1:false"), "expected slot 0 active after shrink: {html}");
}

#[test]
fn avatar_resets_after_empty_src_and_syncs_explicit_id() {
    #[component]
    fn Host() -> Element {
        let mut step = use_signal(|| 0usize);
        let mut src = use_signal(|| "a.png".to_owned());
        use_effect(move || {
            let cur = *step.read();
            match cur {
                0 => {
                    step.set(1);
                    src.set(String::new());
                }
                1 => {
                    step.set(2);
                    src.set("a.png".to_owned());
                }
                _ => {}
            }
        });
        rsx! {
            avatar::Root {
                avatar::Image { id: "custom-avatar", src: src(), alt: "Ada" }
                avatar::Fallback { "AL" }
            }
        }
    }
    let html = render_ticks(VirtualDom::new(Host), 8);
    assert!(html.contains(r#"id="custom-avatar""#), "expected explicit id: {html}");
    assert!(html.contains(r#"data-state="loading""#), "expected reset to loading: {html}");
    assert!(html.contains(r#"data-slot="avatar-fallback""#), "expected fallback: {html}");
}

#[test]
fn accordion_single_mode_caps_default_open_and_drops_removed_item() {
    #[component]
    fn SingleDefaultOpen() -> Element {
        rsx! {
            accordion::Root { allow_multiple_open: false,
                accordion::Item { index: 0, default_open: true,
                    accordion::Header { accordion::Trigger { id: "acc-t0", "One" } }
                    accordion::Content { id: "acc-c0", "Body One" }
                }
                accordion::Item { index: 1, default_open: true,
                    accordion::Header { accordion::Trigger { id: "acc-t1", "Two" } }
                    accordion::Content { id: "acc-c1", "Body Two" }
                }
            }
        }
    }
    let html = render_ticks(VirtualDom::new(SingleDefaultOpen), 3);
    assert_eq!(html.matches(r#"data-slot="accordion-content""#).count(), 1, "{html}");
    assert!(
        html.contains(r#"id="acc-t0""#) && html.contains(r#"aria-controls="acc-c0""#),
        "{html}"
    );

    #[component]
    fn DropCleanupHost() -> Element {
        let mut show_first = use_signal(|| true);
        use_effect(move || {
            if *show_first.peek() {
                show_first.set(false);
            }
        });
        rsx! {
            accordion::Root { allow_multiple_open: false,
                if *show_first.read() {
                    accordion::Item { index: 0, default_open: true,
                        accordion::Header { accordion::Trigger { "First" } }
                        accordion::Content { "First body" }
                    }
                }
                accordion::Item { index: 1, default_open: false,
                    accordion::Header { accordion::Trigger { "Second" } }
                    accordion::Content { "Second body" }
                }
            }
        }
    }
    let dropped_html = render_ticks(VirtualDom::new(DropCleanupHost), 4);
    assert!(!dropped_html.contains("First body"), "removed item should drop: {dropped_html}");
}

#[test]
fn collapsible_guards_aria_controls_and_supports_as_on_trigger() {
    let closed_html = render_ticks(
        VirtualDom::new(|| {
            rsx! {
                collapsible::Root {
                    default_open: false,
                    r#as: move |attrs: Vec<Attribute>| rsx! { section { ..attrs, "wrapped" } },
                    collapsible::Trigger { "Toggle" }
                    collapsible::Content { "Hidden" }
                }
            }
        }),
        1,
    );
    assert!(closed_html.contains(r#"data-closed="""#), "missing data-closed: {closed_html}");
    let trigger_html = render_ticks(
        VirtualDom::new(|| {
            rsx! {
                collapsible::Root { default_open: false,
                    collapsible::Trigger {
                        r#as: move |attrs: Vec<Attribute>| rsx! { a { href: "#details", ..attrs, "Open" } },
                        "Open"
                    }
                    collapsible::Content { "Details" }
                }
            }
        }),
        1,
    );
    assert!(
        !trigger_html.contains("aria-controls="),
        "closed trigger leaked idref: {trigger_html}"
    );
    assert!(
        trigger_html.contains(r##"href="#details""##),
        "missing custom element: {trigger_html}"
    );
    let open_html = render_ticks(
        VirtualDom::new(|| {
            rsx! {
                collapsible::Root { default_open: true,
                    collapsible::Trigger { "Open" }
                    collapsible::Content { id: "col-panel", "Details" }
                }
            }
        }),
        1,
    );
    assert!(open_html.contains(r#"aria-controls="col-panel""#), "missing open idref: {open_html}");
}

#[test]
fn radio_group_supports_empty_value_and_explicit_id() {
    let html = render_ticks(
        VirtualDom::new(|| {
            rsx! {
                radio_group::Root { default_value: String::new(),
                    radio_group::Item { index: 0, value: String::new(), id: "rg-empty", "None" }
                    radio_group::Item { index: 1, value: "all".to_owned(), "All" }
                }
            }
        }),
        3,
    );
    assert!(html.contains(r#"id="rg-empty""#) && html.contains(r#"aria-checked="true""#), "{html}");
}

#[test]
fn switch_thumb_matches_root_data_disabled_format() {
    let en = render_ticks(
        VirtualDom::new(|| rsx! { switch::Root { disabled: false, switch::Thumb {} } }),
        1,
    );
    assert_eq!(en.matches(r#"data-disabled="false""#).count(), 2, "{en}");
    let dis = render_ticks(
        VirtualDom::new(|| rsx! { switch::Root { disabled: true, switch::Thumb {} } }),
        1,
    );
    assert_eq!(dis.matches(r#"data-disabled="true""#).count(), 2, "{dis}");
}

#[test]
fn portal_out_isolates_unrelated_slots() {
    #[component]
    fn Host() -> Element {
        let (p_a, p_b) = (use_portal(), use_portal());
        let mut count = use_signal(|| 1usize);
        use_effect(move || {
            if *count.peek() == 1 {
                count.set(2);
            }
        });
        rsx! {
            PortalIn { portal: p_a, span { "A:{count}" } }
            PortalIn { portal: p_b, span { "B:static" } }
            div { id: "host-a", PortalOut { portal: p_a } }
            div { id: "host-b", PortalOut { portal: p_b } }
        }
    }
    let html = render_ticks(VirtualDom::new(Host), 4);
    assert!(html.contains("A:2") && html.contains("B:static"), "{html}");
}

#[test]
fn tabs_toggle_group_and_toolbar_sync_ids_and_attributes() {
    let tabs_html = render_ticks(
        VirtualDom::new(|| {
            rsx! {
                tabs::Root { default_value: "a".to_owned(),
                    tabs::List {
                        tabs::Tab { value: "a".to_owned(), index: 0, id: "t-a", "A" }
                        tabs::Tab { value: "b".to_owned(), index: 1, "B" }
                    }
                    tabs::Panel { value: "a".to_owned(), index: 0, id: "p-a", "Panel A" }
                    tabs::Panel { value: "b".to_owned(), index: 1, "Panel B" }
                }
            }
        }),
        3,
    );
    assert!(tabs_html.contains(r#"aria-controls="p-a""#), "{tabs_html}");
    assert!(tabs_html.contains(r#"aria-labelledby="t-a""#), "{tabs_html}");
    let tg_html = render_ticks(
        VirtualDom::new(|| {
            rsx! {
                toggle_group::Root { horizontal: false,
                    toggle_group::Item { index: 0, id: "tg-0", "Bold" }
                }
            }
        }),
        2,
    );
    assert!(tg_html.contains(r#"id="tg-0""#) && tg_html.contains(r#"data-orientation="vertical""#));
    let tb_html = render_ticks(
        VirtualDom::new(|| {
            rsx! {
                toolbar::Root {
                    toolbar::Button { index: 0, id: "tb-0", "Save" }
                    toolbar::Separator { horizontal: true, decorative: false }
                }
            }
        }),
        2,
    );
    assert!(tb_html.contains(r#"id="tb-0""#) && tb_html.contains(r#"role="separator""#));
    assert!(tb_html.contains(r#"data-orientation="horizontal""#), "{tb_html}");
}
