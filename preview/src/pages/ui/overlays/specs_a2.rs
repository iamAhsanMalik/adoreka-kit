//! Static API specs for Overlays & Dialogs (part 1b: `ContextMenu`, Dialog, Drawer).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const CONTEXT_MENU_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Context Menu",
    description: "Right-click popup menu clamped to viewport coordinates with Escape dismissal and roving Arrow-key item focus.",
    badge: Some("Menu"),
    styled_code: r#"use adoreka_kit::ui::context_menu;
use dioxus::prelude::*;

#[component]
pub fn CanvasContextMenu() -> Element {
    let mut last = use_signal(|| "None".to_owned());
    rsx! {
        context_menu::Root { open: None,
            context_menu::Trigger { "Right-click this area" }
            context_menu::Popup {
                context_menu::Item { index: 0, on_select: move |()| last.set("Copy link".to_owned()), "Copy link" }
                context_menu::Item { index: 1, on_select: move |()| last.set("Duplicate".to_owned()), "Duplicate" }
                context_menu::Item { index: 2, disabled: true, "Archive (Disabled)" }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::context_menu;
use dioxus::prelude::*;

#[component]
pub fn HeadlessContextMenu() -> Element {
    rsx! {
        context_menu::Root { open: None,
            context_menu::Trigger { "Right-click" }
            context_menu::Popup {
                context_menu::Item { index: 0, "Copy link" }
            }
        }
    }
}"#,
    anatomy: "context_menu::Root { Trigger {} Popup { Item { index, disabled, on_select } } }",
    parts: &[
        PartRow {
            name: "context_menu::Root / Trigger",
            role: "div",
            desc: "Captures contextmenu coordinates.",
        },
        PartRow {
            name: "context_menu::Popup / Item",
            role: "menu/menuitem",
            desc: "Clamped floating menu.",
        },
    ],
    props: &[PropRow {
        name: "Item::index",
        ty: "usize",
        default: "required",
        desc: "Roving focus index.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-disabled",
        values: "open|closed",
        target: "context-menu",
        desc: "Open and disabled states.",
    }],
    keys: &[KeyRow {
        key: "ArrowDown / ArrowUp / Home / End / Escape",
        scope: "context-menu-popup",
        behavior: "Navigates or closes menu.",
    }],
    a11y_notes: "Clamps popup to viewport bounds using pure-Rust geometry helpers.",
};

pub const DIALOG_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Dialog",
    description: "Modal or non-modal dialog supporting focus trapping, scroll lock, backdrop, Escape stack, and outside click dismissal.",
    badge: Some("Focus Trap"),
    styled_code: r#"use adoreka_kit::ui::dialog;
use dioxus::prelude::*;

#[component]
pub fn InviteMemberDialog() -> Element {
    rsx! {
        dialog::Root { open: None, is_modal: true,
            dialog::Trigger { "Invite Team Member" }
            dialog::Backdrop {}
            dialog::Popup {
                dialog::Title { "Invite Team Member" }
                dialog::Description { "Send a workspace invite with Editor permissions." }
                dialog::Close { "Close" }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::dialog;
use dioxus::prelude::*;

#[component]
pub fn HeadlessDialog() -> Element {
    rsx! {
        dialog::Root { open: None, is_modal: true,
            dialog::Trigger { "Open" }
            dialog::Backdrop {}
            dialog::Popup {
                dialog::Title { "Dialog Title" }
                dialog::Close { "Close" }
            }
        }
    }
}"#,
    anatomy: "dialog::Root { Trigger {} Backdrop {} Popup { Title {} Description {} Close {} } }",
    parts: &[
        PartRow {
            name: "dialog::Root / Trigger / Backdrop",
            role: "button",
            desc: "Open state and trigger.",
        },
        PartRow { name: "dialog::Popup (Content)", role: "dialog", desc: "Focus-trapped surface." },
        PartRow {
            name: "dialog::Title / Description / Close",
            role: "h2/p/button",
            desc: "Accessible header and close control.",
        },
    ],
    props: &[PropRow {
        name: "is_modal",
        ty: "bool",
        default: "true",
        desc: "Sets aria-modal=\"true|false\".",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-open",
        values: "open|closed",
        target: "dialog-popup",
        desc: "Visibility state.",
    }],
    keys: &[KeyRow {
        key: "Escape / Tab",
        scope: "dialog-popup",
        behavior: "Dismisses or cycles focus inside modal.",
    }],
    a11y_notes: "Wires aria-labelledby, aria-describedby, aria-modal, and focus trapping automatically.",
};

pub const DRAWER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Drawer",
    description: "Slide-over modal sheet anchored to Left, Right, Top, or Bottom viewport edges with optional Handle bar.",
    badge: Some("4 sides"),
    styled_code: r#"use adoreka_kit::ui::drawer::{self, DrawerSide};
use dioxus::prelude::*;

#[component]
pub fn InspectorDrawer() -> Element {
    rsx! {
        drawer::Root { open: None, side: DrawerSide::Right,
            drawer::Trigger { "Open Right" }
            drawer::Backdrop {}
            drawer::Popup {
                drawer::Handle {}
                drawer::Title { "Inspector Sheet" }
                drawer::Description { "Slides cleanly from any viewport edge." }
                drawer::Close { "Close" }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::drawer::{self, DrawerSide};
use dioxus::prelude::*;

#[component]
pub fn HeadlessDrawer() -> Element {
    rsx! {
        drawer::Root { open: None, side: DrawerSide::Right,
            drawer::Trigger { "Open" }
            drawer::Backdrop {}
            drawer::Popup {
                drawer::Title { "Sheet" }
                drawer::Close { "Close" }
            }
        }
    }
}"#,
    anatomy: "drawer::Root { Trigger {} Backdrop {} Popup { Handle {} Title {} Description {} Close {} } }",
    parts: &[
        PartRow {
            name: "drawer::Root / Trigger / Backdrop",
            role: "button",
            desc: "State and edge config.",
        },
        PartRow {
            name: "drawer::Popup / Handle / Title / Description / Close",
            role: "dialog/h2/p/button",
            desc: "Sheet surface and controls.",
        },
    ],
    props: &[PropRow {
        name: "side",
        ty: "DrawerSide",
        default: "Right",
        desc: "Viewport anchor edge.",
    }],
    variants_info: &[PropRow {
        name: "DrawerSide",
        ty: "enum",
        default: "Right",
        desc: "Left | Right | Top | Bottom",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-side",
        values: "left | right | top | bottom",
        target: "drawer-popup",
        desc: "Slide-in anchor side.",
    }],
    keys: &[KeyRow {
        key: "Escape / Tab",
        scope: "drawer-popup",
        behavior: "Dismisses sheet or cycles trapped focus.",
    }],
    a11y_notes: "Uses role=\"dialog\", aria-modal=\"true\", focus trap, and scroll lock.",
};
