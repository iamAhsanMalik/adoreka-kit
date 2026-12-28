//! Wave 2A overlay & menu parity tests (SSR + `VirtualDom` reactivity).

use adoreka_headless::primitives::{
    context_menu, dialog, drawer, dropdown_menu, hover_card, menubar, popover, toast, tooltip,
};
use dioxus::prelude::*;
use dioxus_vdom::NoOpMutations;

fn render_ticks(app: fn() -> Element, ticks: usize) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    for _ in 0..ticks {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn drawer_side_reactivity_header_footer_and_is_modal() {
    fn drawer_app() -> Element {
        let mut side = use_signal(|| drawer::DrawerSide::Right);
        use_effect(move || {
            if *side.peek() == drawer::DrawerSide::Right {
                side.set(drawer::DrawerSide::Left);
            }
        });
        rsx! {
            drawer::Root {
                default_open: true,
                side: *side.read(),
                drawer::Trigger { "Open" }
                drawer::Backdrop {}
                drawer::Popup {
                    id: "custom-drawer",
                    drawer::Header {
                        drawer::Title { id: "custom-drawer-title", "Nav" }
                        drawer::Description { "Links" }
                    }
                    drawer::Footer {
                        drawer::Close { "Done" }
                    }
                }
            }
            drawer::Root {
                default_open: true,
                side: drawer::DrawerSide::Bottom,
                is_modal: false,
                drawer::Popup { "Non-modal" }
            }
        }
    }

    let html = render_ticks(drawer_app, 4);
    assert!(html.contains(r#"data-side="left""#), "side did not update reactively: {html}");
    assert!(!html.contains(r#"data-side="right""#), "stale side remained: {html}");
    assert!(html.contains(r#"data-side="bottom""#), "second drawer side missing: {html}");
    assert!(html.contains(r#"data-slot="drawer-header""#), "missing drawer-header: {html}");
    assert!(html.contains(r#"data-slot="drawer-footer""#), "missing drawer-footer: {html}");
    assert!(html.contains(r#"id="custom-drawer""#), "missing custom drawer id: {html}");
    assert!(
        html.contains(r#"aria-labelledby="custom-drawer-title""#),
        "title id did not sync to aria-labelledby: {html}"
    );
    assert!(html.contains(r#"aria-modal="true""#), "default modal missing: {html}");
    assert!(html.contains(r#"aria-modal="false""#), "non-modal drawer missing: {html}");
}

#[test]
fn popover_is_modal_and_aria_labelledby() {
    fn popover_app() -> Element {
        rsx! {
            popover::Root {
                default_open: true,
                popover::Trigger { "Info" }
                popover::Popup {
                    popover::Title { id: "pop-title", "Summary" }
                    popover::Description { "Details" }
                    popover::Close { "Close" }
                }
            }
            popover::Root {
                default_open: true,
                is_modal: true,
                popover::Trigger { "Modal" }
                popover::Popup { "Body only" }
            }
        }
    }

    let html = render_ticks(popover_app, 3);
    assert!(html.contains(r#"aria-modal="false""#), "default popover should be non-modal: {html}");
    assert!(html.contains(r#"aria-modal="true""#), "modal popover missing aria-modal=true: {html}");
    assert!(
        html.contains(r#"aria-labelledby="pop-title""#),
        "popover missing synced aria-labelledby: {html}"
    );
    assert!(html.contains(r#"id="pop-title""#), "popover title missing explicit id: {html}");
}

#[test]
fn tooltip_as_prop_and_hover_card_attributes() {
    fn tooltip_and_card_app() -> Element {
        let render_link = Callback::new(|attrs: Vec<Attribute>| {
            rsx! {
                a { href: "#help", ..attrs, "Help link" }
            }
        });
        rsx! {
            tooltip::Root {
                default_open: true,
                close_delay_ms: 250,
                tooltip::Trigger { r#as: Some(render_link), "Ignored" }
                tooltip::Popup { id: "tip-id", "Helpful copy" }
            }
            hover_card::Root {
                default_open: true,
                close_delay_ms: 300,
                hover_card::Trigger { "Profile" }
                hover_card::Popup { id: "card-id",
                    a { href: "#profile", "View" }
                }
            }
        }
    }

    let html = render_ticks(tooltip_and_card_app, 3);
    assert!(html.contains(r##"href="#help""##), "custom r#as anchor missing: {html}");
    assert!(html.contains(r#"data-slot="tooltip-trigger""#), "tooltip slot missing: {html}");
    assert!(html.contains(r#"aria-describedby="tip-id""#), "tooltip describedby missing: {html}");
    assert!(html.contains(r#"role="region""#), "hover card role missing: {html}");
    assert!(html.contains(r#"id="card-id""#), "hover card id missing: {html}");
}

#[test]
fn dropdown_context_menubar_and_dialog_parity() {
    fn menus_app() -> Element {
        let mut second_idx = use_signal(|| 1usize);
        use_effect(move || {
            if *second_idx.peek() == 1 {
                second_idx.set(2);
            }
        });
        rsx! {
            dropdown_menu::Root {
                default_open: true,
                roving_loop: false,
                dropdown_menu::Trigger { "Actions" }
                dropdown_menu::Popup { auto_position: false,
                    dropdown_menu::Item::<&'static str> { index: 0, value: "a", "Edit" }
                    dropdown_menu::Item::<&'static str> { index: 1, value: "b", "Delete" }
                }
            }
            context_menu::Root {
                default_open: true,
                disabled: true,
                roving_loop: false,
                context_menu::Trigger { "Canvas" }
                context_menu::Popup {
                    context_menu::Item { index: 0, "Copy" }
                }
            }
            menubar::Root {
                menubar::Menu { index: 0,
                    menubar::Trigger { "File" }
                    menubar::Popup { menubar::Item { "New" } }
                }
                menubar::Menu { index: *second_idx.read(),
                    menubar::Trigger { "Edit" }
                    menubar::Popup { menubar::Item { "Undo" } }
                }
            }
            dialog::Root {
                default_open: true,
                dialog::Trigger { id: "dlg-trig", "Open Dialog" }
                dialog::Popup {
                    dialog::Title { "Dialog" }
                    dialog::Close { "Close" }
                }
            }
        }
    }

    let html = render_ticks(menus_app, 4);
    assert!(
        html.contains(r#"data-slot="context-menu" data-state="open" data-disabled="true""#)
            || (html.contains(r#"data-slot="context-menu""#)
                && html.contains(r#"data-disabled="true""#)),
        "context menu disabled attr missing: {html}"
    );
    assert!(html.contains(r#"role="menubar""#), "menubar role missing: {html}");
    assert!(html.contains(r#"tabindex="0""#), "menubar root should be focusable: {html}");
    assert!(html.contains(r#"-item-2""#), "dynamic menubar menu index did not update: {html}");
    assert!(html.contains(r#"id="dlg-trig""#), "dialog trigger custom id missing: {html}");
}

#[test]
fn toast_max_toasts_eviction_and_semantic_list() {
    fn toast_app() -> Element {
        let mut toasts = toast::use_toast();
        let mut seeded = use_signal(|| false);
        use_effect(move || {
            if !*seeded.peek() {
                seeded.set(true);
                let _ =
                    toasts.info("Pinned".to_string(), toast::ToastOptions::new().permanent(true));
                let _ = toasts.info("Old 1".to_string(), toast::ToastOptions::new());
                let _ = toasts.warning("Old 2".to_string(), toast::ToastOptions::new());
                let _ = toasts.error("Newest".to_string(), toast::ToastOptions::new());
            }
        });
        rsx! {
            toast::List {
                toast::Item {
                    toast_type: toast::ToastType::Success,
                    toast::Title { "Manual item" }
                }
            }
        }
    }

    fn root_app() -> Element {
        rsx! {
            toast::Provider { max_toasts: 3, toast_app {} }
        }
    }

    let html = render_ticks(root_app, 4);
    assert!(html.contains("<ol "), "toast::List should render <ol>: {html}");
    assert!(html.contains("<li "), "toast::Item / Root should render <li>: {html}");
    assert!(html.contains(r#"role="alert""#), "error toast should expose role=alert: {html}");
    assert!(html.contains(r#"role="status""#), "info toast should expose role=status: {html}");
    assert!(html.contains("Pinned"), "permanent toast must not be evicted: {html}");
    assert!(!html.contains("Old 1"), "oldest non-permanent toast should be evicted: {html}");
    assert!(html.contains("Old 2"), "second newest toast should remain: {html}");
    assert!(html.contains("Newest"), "newest toast should remain: {html}");
    assert!(html.contains("Manual item"), "toast::Item alias should render: {html}");
}
