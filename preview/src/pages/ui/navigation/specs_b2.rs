//! Static API specs for Navigation & Menus (part 2b: `TablePagination`, Tabs, Toolbar, `UserMenu`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const TABLE_PAGINATION_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Table Pagination",
    description: "Accessible <nav aria-label=\"Pagination\"> bar with live range summary, page-size selector, and first/prev/next/last controls.",
    badge: Some("Nav"),
    styled_code: r#"use adoreka_kit::ui::table_pagination::TablePaginationBar;
use dioxus::prelude::*;

#[component]
pub fn ComponentsTablePagination() -> Element {
    let mut page = use_signal(|| 2_usize);
    let mut size = use_signal(|| 15_usize);
    rsx! {
        TablePaginationBar {
            page: *page.read(),
            page_size: *size.read(),
            total_items: 142,
            item_label: "components".to_owned(),
            on_page_change: move |p| page.set(p),
            on_page_size_change: move |s| size.set(s),
        }
    }
}"#,
    headless_code: r"use adoreka_kit::ui::table_pagination::TablePaginationBar;
use dioxus::prelude::*;

#[component]
pub fn HeadlessTablePagination() -> Element {
    let mut page = use_signal(|| 1_usize);
    rsx! { TablePaginationBar { page: *page.read(), page_size: 15, total_items: 142, on_page_change: move |p| page.set(p) } }
}",
    anatomy: "TablePaginationBar { page, page_size, total_items, page_size_options, item_label, on_page_change, on_page_size_change }",
    parts: &[PartRow {
        name: "TablePaginationBar",
        role: "navigation",
        desc: "Live summary, size select, and nav buttons.",
    }],
    props: &[PropRow {
        name: "page_size_options",
        ty: "Vec<usize>",
        default: "[8, 15, 25, 50]",
        desc: "Selectable page sizes.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "table-pagination-bar | -summary | -size | -first | -prev | -status | -next | -last",
        target: "all parts",
        desc: "Pagination slots.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "pagination buttons",
        behavior: "Jumps first, previous, next, or last page.",
    }],
    a11y_notes: "Announces range changes via aria-live=\"polite\" and labels every icon button.",
};

pub const TABS_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Tabs",
    description: "WAI-ARIA tablist supporting Horizontal and Vertical orientations, roving Arrow focus, disabled tabs, and keep_mounted panels.",
    badge: Some("H / V"),
    styled_code: r#"use adoreka_kit::ui::tabs;
use dioxus::prelude::*;

#[component]
pub fn SettingsTabs() -> Element {
    rsx! {
        tabs::Root { value: None, default_value: "general".to_owned(),
            tabs::List {
                tabs::Tab { index: 0, value: "general", "General" }
                tabs::Tab { index: 1, value: "tokens", "Tokens" }
                tabs::Tab { index: 2, value: "billing", disabled: true, "Disabled" }
            }
            tabs::Panel { index: 0, value: "general", "General workspace settings." }
            tabs::Panel { index: 1, value: "tokens", "Design token overrides." }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::tabs;
use dioxus::prelude::*;

#[component]
pub fn HeadlessTabs() -> Element {
    rsx! {
        tabs::Root { value: None, default_value: "a".to_owned(),
            tabs::List { tabs::Tab { index: 0, value: "a", "Tab A" } }
            tabs::Panel { index: 0, value: "a", "Panel A" }
        }
    }
}"#,
    anatomy: "tabs::Root { List { Tab { index, value, disabled } } Panel { index, value, keep_mounted } }",
    parts: &[
        PartRow {
            name: "tabs::Root / List",
            role: "tablist",
            desc: "Coordinates active tab and axis.",
        },
        PartRow {
            name: "tabs::Tab (Trigger) / Panel (Content)",
            role: "tab/tabpanel",
            desc: "Paired tab button and panel.",
        },
    ],
    props: &[
        PropRow {
            name: "horizontal",
            ty: "bool",
            default: "true",
            desc: "Horizontal or vertical axis.",
        },
        PropRow {
            name: "keep_mounted",
            ty: "bool",
            default: "false",
            desc: "Keeps inactive panel in DOM via hidden.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-orientation",
        values: "active|inactive / horizontal|vertical",
        target: "tabs-tab/panel",
        desc: "Tab state tokens.",
    }],
    keys: &[KeyRow {
        key: "Arrows / Home / End",
        scope: "tabs-tab",
        behavior: "Moves roving focus between tabs.",
    }],
    a11y_notes: "Automatically wires aria-controls, aria-labelledby, aria-selected, and aria-orientation.",
};

pub const TOOLBAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Toolbar",
    description: "Grouping role=\"toolbar\" container supporting horizontal and vertical layouts with roving tabindex and perpendicular separators.",
    badge: Some("Roving"),
    styled_code: r#"use adoreka_kit::ui::toolbar;
use dioxus::prelude::*;

#[component]
pub fn EditorToolbar() -> Element {
    rsx! {
        toolbar::Root { aria_label: "Editor actions",
            toolbar::Button { index: 0, "Undo" }
            toolbar::Button { index: 1, "Redo" }
            toolbar::Separator {}
            toolbar::Button { index: 2, "Bold" }
            toolbar::Button { index: 3, disabled: true, "Disabled" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::toolbar;
use dioxus::prelude::*;

#[component]
pub fn HeadlessToolbar() -> Element {
    rsx! {
        toolbar::Root { aria_label: "Actions",
            toolbar::Button { index: 0, "Undo" }
            toolbar::Button { index: 1, "Redo" }
        }
    }
}"#,
    anatomy: "toolbar::Root { Button { index, disabled, on_click } Separator {} }",
    parts: &[
        PartRow { name: "toolbar::Root", role: "toolbar", desc: "Manages axis and roving focus." },
        PartRow {
            name: "toolbar::Button / Separator",
            role: "button/separator",
            desc: "Focusable actions and perpendicular divider.",
        },
    ],
    props: &[PropRow {
        name: "horizontal",
        ty: "ReadSignal<bool>",
        default: "true",
        desc: "Navigation axis.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-orientation / data-disabled",
        values: "horizontal | vertical",
        target: "toolbar",
        desc: "Layout tokens.",
    }],
    keys: &[KeyRow {
        key: "Arrows / Home / End",
        scope: "toolbar-button",
        behavior: "Moves roving focus inside toolbar.",
    }],
    a11y_notes: "Automatically sets separator aria-orientation perpendicular to the toolbar axis.",
};

pub const USER_MENU_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "User Menu",
    description: "Account profile dropdown displaying avatar or derived initials, name, email, role badge, action items, and sign-out.",
    badge: Some("Profile"),
    styled_code: r#"use adoreka_kit::ui::user_menu::{UserMenu, UserMenuItem, UserProfileInfo};
use dioxus::prelude::*;

#[component]
pub fn AccountUserMenu() -> Element {
    let profile = UserProfileInfo::new("Amina Malik", "amina@adoreka.dev").role("Admin");
    let items = vec![
        UserMenuItem::new("profile", "Profile"),
        UserMenuItem::new("billing", "Billing"),
    ];
    rsx! {
        UserMenu {
            profile,
            items,
            on_action: move |_id| {},
            on_sign_out: move |()| {},
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::user_menu::{UserMenu, UserMenuItem, UserProfileInfo};
use dioxus::prelude::*;

#[component]
pub fn HeadlessUserMenu() -> Element {
    let profile = UserProfileInfo::new("Amina Malik", "amina@adoreka.dev");
    rsx! { UserMenu { profile, items: vec![UserMenuItem::new("profile", "Profile")], on_action: move |_| {}, on_sign_out: move |()| {} } }
}"#,
    anatomy: "UserMenu { profile: UserProfileInfo, items: Vec<UserMenuItem>, default_open, on_action, on_sign_out }",
    parts: &[PartRow {
        name: "UserMenu",
        role: "button/menu/menuitem",
        desc: "Profile trigger, header, items, and sign-out.",
    }],
    props: &[PropRow {
        name: "profile",
        ty: "UserProfileInfo",
        default: "required",
        desc: "Name, email, optional role/initials/avatar_url.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-open",
        values: "present",
        target: "user-menu",
        desc: "Open state flag.",
    }],
    keys: &[KeyRow {
        key: "Escape",
        scope: "user-menu",
        behavior: "Dismisses profile popup menu.",
    }],
    a11y_notes: "Emits aria-haspopup=\"menu\", aria-expanded, and alt text when avatar_url is provided.",
};
