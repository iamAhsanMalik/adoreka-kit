//! Static API specs for Navigation & Menus (part 1b: Menubar, `MobileBottomNav`, Navbar).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const MENUBAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Menubar",
    description: "Desktop-style horizontal menubar coordinating multiple dropdown menus with ArrowLeft/ArrowRight switching.",
    badge: Some("App Bar"),
    styled_code: r#"use adoreka_kit::ui::menubar;
use dioxus::prelude::*;

#[component]
pub fn AppMenubar() -> Element {
    rsx! {
        menubar::Root {
            menubar::Menu { index: 0,
                menubar::Trigger { "File" }
                menubar::Popup { menubar::Item { "New" } menubar::Item { "Open" } }
            }
            menubar::Menu { index: 1,
                menubar::Trigger { "Edit" }
                menubar::Popup { menubar::Item { "Undo" } menubar::Item { "Redo" } }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::menubar;
use dioxus::prelude::*;

#[component]
pub fn HeadlessMenubar() -> Element {
    rsx! {
        menubar::Root {
            menubar::Menu { index: 0,
                menubar::Trigger { "File" }
                menubar::Popup { menubar::Item { "Open" } }
            }
        }
    }
}"#,
    anatomy: "menubar::Root { Menu { index, Trigger {} Popup { Item {} } } }",
    parts: &[
        PartRow {
            name: "menubar::Root / Menu",
            role: "menubar",
            desc: "Coordinates active open menu index.",
        },
        PartRow {
            name: "menubar::Trigger / Popup / Item",
            role: "menuitem/menu",
            desc: "Menu buttons and lists.",
        },
    ],
    props: &[PropRow {
        name: "Menu::index",
        ty: "usize",
        default: "required",
        desc: "Zero-based position inside menubar.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-disabled",
        values: "open|closed",
        target: "menubar-menu",
        desc: "Open menu state.",
    }],
    keys: &[KeyRow {
        key: "ArrowLeft / ArrowRight / ArrowDown / Escape",
        scope: "menubar",
        behavior: "Switches or dismisses menus.",
    }],
    a11y_notes: "Maintains roving tabindex across menubar triggers and hover-switching when open.",
};

pub const MOBILE_BOTTOM_NAV_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Mobile Bottom Nav",
    description: "Compact bottom tab navigation landmark supporting icon+label items, text-only items, active page, and accent callout.",
    badge: Some("Mobile"),
    styled_code: r#"use adoreka_kit::ui::mobile_bottom_nav::{MobileBottomNav, MobileNavItem};
use dioxus::prelude::*;

#[component]
pub fn AppBottomNav() -> Element {
    let mut tab = use_signal(|| "home".to_owned());
    let items = vec![
        MobileNavItem::new("home", "Home").active(*tab.read() == "home"),
        MobileNavItem::new("new", "New").accent(true),
        MobileNavItem::new("settings", "Settings").active(*tab.read() == "settings"),
    ];
    rsx! { MobileBottomNav { items, on_select: move |id| tab.set(id) } }
}"#,
    headless_code: r#"use adoreka_kit::ui::mobile_bottom_nav::{MobileBottomNav, MobileNavItem};
use dioxus::prelude::*;

#[component]
pub fn HeadlessBottomNav() -> Element {
    let items = vec![MobileNavItem::new("home", "Home"), MobileNavItem::new("profile", "Profile")];
    rsx! { MobileBottomNav { items, on_select: move |_| {} } }
}"#,
    anatomy: "MobileBottomNav { items: Vec<MobileNavItem>, aria_label, on_select }",
    parts: &[PartRow {
        name: "MobileBottomNav",
        role: "navigation",
        desc: "Tab bar landmark with buttons.",
    }],
    props: &[PropRow {
        name: "items",
        ty: "Vec<MobileNavItem>",
        default: "required",
        desc: "Items with optional icon, active, and accent.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-active / data-accent",
        values: "present",
        target: "mobile-bottom-nav-item",
        desc: "Active and emphasized tabs.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "mobile-bottom-nav-item",
        behavior: "Selects navigation tab.",
    }],
    a11y_notes: "Marks current tab via aria-current=\"page\" and hides decorative icons.",
};

pub const NAVBAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Navbar",
    description: "Top-level navigation landmark supporting expandable submenu panels alongside direct anchor links and action buttons.",
    badge: Some("Landmark"),
    styled_code: r##"use adoreka_kit::ui::navbar;
use dioxus::prelude::*;

#[component]
pub fn SiteNavbar() -> Element {
    rsx! {
        navbar::Root {
            navbar::Nav { index: 0,
                navbar::Trigger { "Products ▾" }
                navbar::Popup {
                    navbar::Item { href: "#/charts", "Charts" }
                    navbar::Item { href: "#/data-grid", "Data Grid" }
                }
            }
            navbar::Item { href: "#/ui", current: true, "UI" }
            navbar::Item { "Pricing" }
        }
    }
}"##,
    headless_code: r#"use adoreka_kit::ui::navbar;
use dioxus::prelude::*;

#[component]
pub fn HeadlessNavbar() -> Element {
    rsx! {
        navbar::Root {
            navbar::Item { href: "/docs", "Docs" }
            navbar::Item { href: "/pricing", "Pricing" }
        }
    }
}"#,
    anatomy: "navbar::Root { Nav { index, Trigger {} Popup { Item { href? } } } Item {} }",
    parts: &[
        PartRow {
            name: "navbar::Root / Nav / Trigger / Popup",
            role: "navigation/button",
            desc: "Expandable section group.",
        },
        PartRow {
            name: "navbar::Item",
            role: "link/button",
            desc: "Renders <a> with href or <button> otherwise.",
        },
    ],
    props: &[PropRow {
        name: "Item::current",
        ty: "bool",
        default: "false",
        desc: "Sets aria-current=\"page\".",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-disabled",
        values: "open|closed",
        target: "navbar-nav",
        desc: "Submenu visibility state.",
    }],
    keys: &[KeyRow { key: "Escape", scope: "navbar", behavior: "Closes any open submenu panel." }],
    a11y_notes: "Emits <nav aria-label=\"...\">, aria-expanded, aria-controls, and aria-current=\"page\".",
};
