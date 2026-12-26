//! Overlay, navigation, toast, drag-and-drop, and virtual-list fixtures for `#/harness`.

use adoreka_kit::ui::{
    DrawerSide, SidebarNavItem, SidebarNavSection, ToastPosition, ToastType, alert_dialog,
    context_menu, dialog, drag_and_drop_list, drawer, dropdown_menu, hover_card, menubar, navbar,
    popover, sidebar_frame, toast, tooltip, virtual_list,
};
use dioxus::prelude::*;

/// Mounts all overlay, menu, navigation, toast, drag-and-drop, and virtual-list fixtures.
#[component]
pub fn OverlaysWorkspaceHarness() -> Element {
    rsx! {
        section { "aria-label": "Overlays and Workspace Harness", style: "display: grid; gap: 1rem;",
            div { "data-testid": "harness-alert-dialog",
                alert_dialog::Root {
                    alert_dialog::Trigger { "Open Alert Dialog" }
                    alert_dialog::Backdrop {}
                    alert_dialog::Popup {
                        alert_dialog::Title { "Confirm Action" }
                        alert_dialog::Description { "Please confirm this action." }
                        alert_dialog::Actions {
                            alert_dialog::Close { "Cancel" }
                            alert_dialog::Action { "Confirm" }
                        }
                    }
                }
            }
            div { "data-testid": "harness-dialog",
                dialog::Root {
                    dialog::Trigger { "Open Dialog" }
                    dialog::Backdrop {}
                    dialog::Popup {
                        dialog::Title { "Settings Dialog" }
                        dialog::Description { "Adjust preferences here." }
                        dialog::Close { "Close" }
                    }
                }
            }
            div { "data-testid": "harness-drawer",
                drawer::Root { side: DrawerSide::Right,
                    drawer::Trigger { "Open Sheet" }
                    drawer::Backdrop {}
                    drawer::Popup {
                        drawer::Handle {}
                        drawer::Title { "Drawer Sheet" }
                        drawer::Description { "Side sheet content." }
                        drawer::Close { "Close Sheet" }
                    }
                }
            }
            div { "data-testid": "harness-popover",
                popover::Root {
                    popover::Trigger { "Open Popover" }
                    popover::Popup {
                        popover::Title { "Popover Title" }
                        popover::Description { "Popover details." }
                        popover::Close { "Dismiss" }
                    }
                }
            }
            div { "data-testid": "harness-tooltip",
                tooltip::Root {
                    tooltip::Trigger { "Hover Trigger" }
                    tooltip::Popup { "Tooltip help text" }
                }
            }
            div { "data-testid": "harness-hover-card",
                hover_card::Root {
                    hover_card::Trigger { "Preview Card" }
                    hover_card::Popup { "Hover card details" }
                }
            }
            div { "data-testid": "harness-dropdown-menu",
                dropdown_menu::Root {
                    dropdown_menu::Trigger { "Actions Menu" }
                    dropdown_menu::Popup {
                        dropdown_menu::Item::<String> { index: 0, value: "edit".to_owned(), "Edit" }
                    }
                }
            }
            div { "data-testid": "harness-context-menu",
                context_menu::Root {
                    context_menu::Trigger { "Context Area" }
                    context_menu::Popup {
                        context_menu::Item { index: 0, "Copy Item" }
                    }
                }
            }
            div { "data-testid": "harness-menubar",
                menubar::Root {
                    menubar::Menu { index: 0,
                        menubar::Trigger { "File" }
                        menubar::Popup { menubar::Item { "New" } }
                    }
                }
            }
            div { "data-testid": "harness-navbar",
                navbar::Root {
                    navbar::Nav { index: 0,
                        navbar::Trigger { "Products" }
                        navbar::Popup {
                            navbar::Item { href: "#/charts".to_owned(), current: true, "Charts" }
                        }
                    }
                }
            }
            div { "data-testid": "harness-sidebar",
                sidebar_frame::SidebarFrame {
                    aria_label: "Harness Sidebar".to_owned(),
                    sections: vec![SidebarNavSection::new(
                        "main",
                        vec![SidebarNavItem::new("overview", "Overview").active(true)],
                    )],
                }
            }
            div { "data-testid": "harness-toast",
                toast::Provider { position: ToastPosition::BottomRight,
                    toast::List {
                        toast::Root { toast_type: ToastType::Success,
                            toast::Title { "Saved" }
                            toast::Description { "Changes persisted." }
                            toast::Close { "Dismiss notification" }
                        }
                    }
                }
            }
            div { "data-testid": "harness-dnd-list",
                drag_and_drop_list::Root {
                    default_items: vec!["Alpha".to_owned(), "Beta".to_owned()],
                    drag_and_drop_list::Instructions { "Use Space to grab and Arrow keys to move." }
                    drag_and_drop_list::LiveRegion {}
                    drag_and_drop_list::Items {
                        drag_and_drop_list::Item { index: 0, "Alpha" }
                        drag_and_drop_list::Item { index: 1, "Beta" }
                    }
                }
            }
            div { "data-testid": "harness-virtual-list",
                virtual_list::Root {
                    total_items: 40,
                    render_item: Callback::new(|i| rsx! { "Virtual Row {i}" }),
                }
            }
        }
    }
}
