//! Regression tests for PR 4 Wave 2 Batch B overlays and menus.

use adoreka_headless::core::{ContentAlign, ContentSide};
use adoreka_headless::primitives::{
    alert_dialog, context_menu, dialog, dropdown_menu, hover_card, menubar, navbar, popover, toast,
    tooltip,
};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn render_with_effects(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dioxus_ssr::render(&dom)
}

#[test]
fn dialog_and_alert_dialog_emit_state_and_sync_caller_ids() {
    #[component]
    fn DialogApp() -> Element {
        rsx! {
            dialog::Root { default_open: true,
                dialog::Trigger { "Open" }
                dialog::Backdrop {}
                dialog::Popup { id: "caller-id",
                    dialog::Title { "Confirm" }
                    dialog::Description { "Proceed?" }
                    dialog::Close { "Close" }
                }
            }
        }
    }

    #[component]
    fn AlertApp() -> Element {
        rsx! {
            alert_dialog::Root { default_open: true,
                alert_dialog::Trigger { "Delete" }
                alert_dialog::Backdrop {}
                alert_dialog::Popup {
                    alert_dialog::Title { "Delete item" }
                    alert_dialog::Description { "Cannot undo." }
                    alert_dialog::Actions {
                        alert_dialog::Close { "Cancel" }
                        alert_dialog::Action { "Delete" }
                    }
                }
            }
        }
    }

    let d = render_with_effects(DialogApp);
    assert!(d.contains("role=\"dialog\""));
    assert!(d.contains("data-state=\"open\""));
    assert!(d.contains("id=\"caller-id\""));
    assert!(d.contains("aria-controls=\"caller-id\""));

    let a = render(AlertApp);
    assert!(a.contains("role=\"alertdialog\""));
    assert!(a.contains("data-slot=\"alert-dialog-trigger\""));
    assert!(a.contains("data-state=\"open\""));
    assert!(a.contains("tabindex=\"0\""));
}

#[test]
fn popover_tooltip_and_hover_card_preserve_styles_and_disabled_attrs() {
    #[component]
    fn OverlayApp() -> Element {
        rsx! {
            popover::Root { default_open: true,
                popover::Trigger { "Toggle" }
                popover::Popup {
                    side: ContentSide::Top,
                    align: ContentAlign::End,
                    auto_position: false,
                    style: "padding: 8px;",
                    "Body"
                }
            }
            tooltip::Root { disabled: true,
                tooltip::Trigger { "Info" }
                tooltip::Popup { "Tip" }
            }
            hover_card::Root { disabled: false, default_open: true,
                hover_card::Trigger { "Hover" }
                hover_card::Popup { "Card" }
            }
        }
    }

    let html = render(OverlayApp);
    assert!(html.contains("data-side=\"top\""));
    assert!(html.contains("data-align=\"end\""));
    assert!(html.contains("padding: 8px;"));
    assert!(html.contains("data-disabled=\"true\""));
    assert!(html.contains("data-disabled=\"false\""));
    assert!(html.contains("aria-describedby="));
}

#[test]
fn dropdown_context_menubar_navbar_and_toast_emit_parity_attributes() {
    #[component]
    fn MenusApp() -> Element {
        rsx! {
            dropdown_menu::Root { default_open: true,
                dropdown_menu::Trigger { "Menu" }
                dropdown_menu::Popup { auto_position: false,
                    dropdown_menu::Item::<String> { index: 0, value: "a".to_string(), "A" }
                    dropdown_menu::Item::<String> { index: 1, value: "b".to_string(), disabled: true, "B" }
                }
            }
            context_menu::Root { default_open: true,
                context_menu::Trigger { "Right click" }
                context_menu::Popup { style: "min-width: 120px;",
                    context_menu::Item { index: 0, "Copy" }
                }
            }
            menubar::Root {
                menubar::Menu { index: 0,
                    menubar::Trigger { "File" }
                    menubar::Popup {
                        menubar::Item { disabled: true, "Disabled" }
                    }
                }
            }
            navbar::Root {
                navbar::Nav { index: 0,
                    navbar::Trigger { "Docs" }
                    navbar::Popup {
                        navbar::Item { href: "/guide".to_string(), current: true, "Guide" }
                        navbar::Item { disabled: true, "Disabled Action" }
                    }
                }
            }
            toast::Provider {
                toast::List { style: "gap: 8px;",
                    toast::Root { toast_type: toast::ToastType::Error,
                        toast::Title { "Error" }
                    }
                }
            }
        }
    }

    let html = render(MenusApp);
    assert!(html.contains("aria-disabled=\"true\""));
    assert!(html.contains("aria-orientation=\"vertical\""));
    assert!(html.contains("position:fixed;"));
    assert!(html.contains("min-width: 120px;"));
    assert!(html.contains("role=\"menubar\""));
    assert!(html.contains("role=\"region\""));
    assert!(html.contains("tabindex=\"-1\""));
    assert!(html.contains("--toast-count: 0;"));
    assert!(html.contains("gap: 8px;"));
    assert!(html.contains("role=\"alert\""));
}
