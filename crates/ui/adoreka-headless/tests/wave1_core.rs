//! Wave 1A regression tests for core DOM math, attributes, roving, ID sync, and Portal safety.

use adoreka_headless::core::{
    clamp_point_to_viewport, merge_attributes, use_id_or, use_roving_state, use_unique_id,
};
use adoreka_headless::primitives::portal::{PortalIn, PortalOut, use_portal};
use adoreka_headless::primitives::toast;
use dioxus::prelude::*;
use dioxus_vdom::{AttributeValue, NoOpMutations};

#[test]
fn clamp_point_to_viewport_guards_non_finite_inputs() {
    assert_eq!(clamp_point_to_viewport(42, 77, f64::NAN, 100.0, 800.0, 600.0, 8), (42, 77));
    assert_eq!(clamp_point_to_viewport(42, 77, 100.0, f64::INFINITY, 800.0, 600.0, 8), (42, 77));
    assert_eq!(
        clamp_point_to_viewport(42, 77, 100.0, 100.0, f64::NEG_INFINITY, 600.0, 8),
        (42, 77)
    );
    assert_eq!(clamp_point_to_viewport(42, 77, 100.0, 100.0, 800.0, f64::NAN, 8), (42, 77));
}

#[test]
fn merge_attributes_preserves_text_over_none_for_class_and_style() {
    let base = vec![
        Attribute::new("class", "base-cls", None, false),
        Attribute::new("style", "color: red;", None, false),
    ];
    let overlay = vec![
        Attribute::new("class", AttributeValue::None, None, true),
        Attribute::new("style", AttributeValue::None, None, false),
    ];
    let merged = merge_attributes(vec![base, overlay]);

    let cls = merged.iter().find(|a| a.name == "class");
    assert_eq!(cls.map(|a| &a.value), Some(&AttributeValue::Text("base-cls".into())));
    assert_eq!(cls.map(|a| a.volatile), Some(true));

    let style = merged.iter().find(|a| a.name == "style");
    assert_eq!(style.map(|a| &a.value), Some(&AttributeValue::Text("color: red;".into())));
    assert_eq!(style.map(|a| a.volatile), Some(false));
}

#[test]
fn roving_focus_first_and_last_leave_focus_when_all_disabled() {
    #[component]
    fn AllDisabled() -> Element {
        let roving = use_roving_state(2);
        roving.sync_items(vec![("a".into(), true), ("b".into(), true), ("c".into(), true)]);
        let mut ran = use_signal(|| false);
        let mut results = use_signal(|| (99usize, 99usize, 99usize));
        let t0 = roving.is_tab_stop(0);
        let t1 = roving.is_tab_stop(1);
        let t2 = roving.is_tab_stop(2);
        use_effect(move || {
            if !*ran.peek() {
                ran.set(true);
                let first = roving.focus_first();
                let last = roving.focus_last();
                let cur = *roving.focused_index.peek();
                results.set((first, last, cur));
            }
        });
        let (first, last, cur) = *results.read();
        rsx! {
            div {
                "data-first": "{first}",
                "data-last": "{last}",
                "data-cur": "{cur}",
                "data-tabs": "{t0},{t1},{t2}",
            }
        }
    }

    let mut dom = VirtualDom::new(AllDisabled);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    dom.render_immediate(&mut NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("data-first=\"2\""), "expected focus_first to stay at 2: {html}");
    assert!(html.contains("data-last=\"2\""), "expected focus_last to stay at 2: {html}");
    assert!(html.contains("data-cur=\"2\""), "expected focused_index to stay at 2: {html}");
    assert!(
        html.contains("data-tabs=\"false,false,false\""),
        "no tab stop when all disabled: {html}"
    );
}

#[test]
fn roving_register_index_shift_clears_old_slot_and_empty_tab_stop() {
    #[component]
    fn ShiftDemo() -> Element {
        let roving = use_roving_state(1);
        let mut shifted = use_signal(|| false);
        let idx = usize::from(*shifted.read());
        roving.register(idx, "item-a".into(), false);
        let empty_t0 = roving.is_tab_stop(0);
        let empty_t1 = roving.is_tab_stop(1);
        use_effect(move || {
            if !*shifted.peek() {
                shifted.set(true);
            }
        });
        let t0 = roving.is_tab_stop(0);
        let t1 = roving.is_tab_stop(1);
        rsx! {
            div {
                "data-idx": "{idx}",
                "data-empty": "{empty_t0},{empty_t1}",
                "data-tabs": "{t0},{t1}",
            }
        }
    }

    let mut dom = VirtualDom::new(ShiftDemo);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    dom.render_immediate(&mut NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("data-idx=\"1\""), "expected item shifted to index 1: {html}");
    assert!(html.contains("data-tabs=\"false,true\""), "old slot 0 must be cleared: {html}");
}

#[test]
fn roving_empty_is_tab_stop_matches_focused_or_tabbable_flag() {
    #[component]
    fn EmptyStops() -> Element {
        let r_default = use_roving_state(1);
        let r_tabbable = use_roving_state(1).with_tabbable_when_empty(true);
        rsx! {
            div {
                "data-def0": "{r_default.is_tab_stop(0)}",
                "data-def1": "{r_default.is_tab_stop(1)}",
                "data-tab0": "{r_tabbable.is_tab_stop(0)}",
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { EmptyStops {} });
    assert!(html.contains("data-def0=\"false\""));
    assert!(html.contains("data-def1=\"true\""));
    assert!(html.contains("data-tab0=\"true\""));
}

#[test]
fn use_id_or_syncs_gen_id_and_restores_on_unmount() {
    #[derive(Props, Clone, PartialEq)]
    struct ChildProps {
        gen_id: Signal<String>,
        user_id: ReadSignal<Option<String>>,
    }

    #[component]
    fn Child(props: ChildProps) -> Element {
        let resolved = use_id_or(props.gen_id, props.user_id);
        rsx! { span { "data-child": "{resolved}" } }
    }

    #[component]
    fn Parent() -> Element {
        let gen_id = use_unique_id();
        let custom = use_signal(|| Some("custom-id".to_string()));
        let cur_gen = gen_id.read().clone();
        rsx! {
            div { "data-gen": "{cur_gen}",
                Child { gen_id, user_id: custom }
            }
        }
    }

    let mut dom = VirtualDom::new(Parent);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    dom.render_immediate(&mut NoOpMutations);
    let html_custom = dioxus_ssr::render(&dom);
    assert!(
        html_custom.contains("data-gen=\"custom-id\""),
        "expected gen_id synced to custom-id: {html_custom}"
    );

    // Also verify unmount restores original generated ID.
    #[component]
    fn UnmountParent() -> Element {
        let gen_id = use_unique_id();
        let mut mounted = use_signal(|| true);
        let custom = use_signal(|| Some("override-id".to_string()));
        let cur_gen = gen_id.read().clone();
        use_effect(move || {
            if *mounted.peek() {
                mounted.set(false);
            }
        });
        rsx! {
            div { "data-gen": "{cur_gen}",
                if *mounted.read() {
                    Child { gen_id, user_id: custom }
                }
            }
        }
    }

    let mut dom2 = VirtualDom::new(UnmountParent);
    dom2.rebuild_in_place();
    dom2.render_immediate(&mut NoOpMutations);
    dom2.render_immediate(&mut NoOpMutations);
    let html_unmounted = dioxus_ssr::render(&dom2);
    assert!(
        html_unmounted.contains("data-gen=\"adk-1\""),
        "expected gen_id restored on unmount: {html_unmounted}"
    );
}

#[test]
fn portal_ssr_and_safe_teardown_do_not_panic() {
    #[component]
    fn PortalOwner() -> Element {
        let portal = use_portal();
        rsx! {
            div {
                PortalIn { portal, span { "wave1-portal-body" } }
                div { id: "portal-host", PortalOut { portal } }
            }
        }
    }

    #[component]
    fn Wrapper() -> Element {
        let mut show = use_signal(|| true);
        use_effect(move || {
            if *show.peek() {
                show.set(false);
            }
        });
        rsx! {
            div {
                if *show.read() {
                    PortalOwner {}
                }
            }
        }
    }

    let ssr = dioxus_ssr::render_element(rsx! { PortalOwner {} });
    assert!(ssr.contains("wave1-portal-body"), "expected portal content in SSR: {ssr}");

    let mut dom = VirtualDom::new(Wrapper);
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    dom.render_immediate(&mut NoOpMutations);
    let after = dioxus_ssr::render(&dom);
    assert!(!after.contains("wave1-portal-body"), "expected portal torn down cleanly: {after}");
}

#[test]
fn toast_list_allows_caller_id_override() {
    #[component]
    fn ToastDemo() -> Element {
        rsx! {
            toast::Provider {
                toast::List { id: "custom-toast-region" }
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { ToastDemo {} });
    assert!(
        html.contains("id=\"custom-toast-region\""),
        "expected caller id to override base id: {html}"
    );
}
