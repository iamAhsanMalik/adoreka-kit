//! Static API specs for Navigation & Menus (part 1: first 6 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const BREADCRUMB_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Breadcrumb",
    description: "Semantic <nav aria-label=\"Breadcrumb\"> trail with Link, terminal Page (aria-current=\"page\"), decorative Separator, and Ellipsis.",
    badge: Some("ARIA"),
    styled_code: "use adoreka_kit::ui::breadcrumb;\nrsx! { breadcrumb::Root { breadcrumb::List { breadcrumb::Item { breadcrumb::Link { href: \"/\", \"Home\" } } breadcrumb::Separator { \"/\" } breadcrumb::Item { breadcrumb::Page { \"Current\" } } } } }",
    headless_code: "// Pure semantic nav/ol/li markup with zero CSS.",
    anatomy: "breadcrumb::Root { List { Item { Link {} | Page {} | Ellipsis {} } Separator {} } }",
    parts: &[
        PartRow {
            name: "breadcrumb::Root / List / Item",
            role: "nav/ol/li",
            desc: "Landmark and ordered trail list.",
        },
        PartRow {
            name: "breadcrumb::Link / Page / Separator / Ellipsis",
            role: "a/link/presentation",
            desc: "Links, active page, and collapsed divider.",
        },
    ],
    props: &[PropRow {
        name: "aria_label",
        ty: "String",
        default: "\"Breadcrumb\"",
        desc: "Navigation landmark label.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "breadcrumb | -list | -item | -link | -page | -separator | -ellipsis",
        target: "all parts",
        desc: "Breadcrumb slots.",
    }],
    keys: &[],
    a11y_notes: "Marks current page via aria-current=\"page\" and hides separators from assistive technology.",
};

pub const DROPDOWN_MENU_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Dropdown Menu",
    description: "Button-triggered popup menu exposing role=\"menu\", aria-haspopup=\"menu\", roving Arrow focus, and outside/Escape dismiss.",
    badge: Some("Menu"),
    styled_code: "use adoreka_kit::ui::dropdown_menu;\nrsx! { dropdown_menu::Root { open: None, dropdown_menu::Trigger { \"Actions\" } dropdown_menu::Popup { dropdown_menu::Item { index: 0, value: \"edit\", \"Edit\" } } } }",
    headless_code: "// Omit AdorekaStyles for unstyled role=\"menu\".",
    anatomy: "dropdown_menu::Root { Trigger {} Popup { Item { index, value, disabled, on_select } } }",
    parts: &[
        PartRow {
            name: "dropdown_menu::Root / Trigger",
            role: "button",
            desc: "Menu coordinator and trigger button.",
        },
        PartRow {
            name: "dropdown_menu::Popup / Item",
            role: "menu/menuitem",
            desc: "Popup container and actions.",
        },
    ],
    props: &[PropRow {
        name: "Item::on_select",
        ty: "Callback<T>",
        default: "noop",
        desc: "Invoked with value on selection.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-disabled",
        values: "open|closed",
        target: "dropdown-menu",
        desc: "State flags.",
    }],
    keys: &[KeyRow {
        key: "ArrowDown / ArrowUp / Home / End / Escape",
        scope: "dropdown-menu",
        behavior: "Opens, navigates, or dismisses.",
    }],
    a11y_notes: "Links Trigger via aria-controls and exposes aria-expanded.",
};

pub const LANGUAGE_SWITCHER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Language Switcher",
    description: "Searchable BCP 47 locale selector displaying native endonyms, English names, and RTL script flags.",
    badge: Some("i18n/RTL"),
    styled_code: "use adoreka_kit::ui::language_switcher::LanguageSwitcher;\nrsx! { LanguageSwitcher { value: \"en\".into(), on_change } }",
    headless_code: "// Same API without AdorekaStyles.",
    anatomy: "LanguageSwitcher { value, options: Vec<LanguageOption>, search_placeholder, default_open, on_change }",
    parts: &[PartRow {
        name: "LanguageSwitcher",
        role: "button/listbox/option",
        desc: "Trigger, search box, and locale listbox.",
    }],
    props: &[PropRow {
        name: "options",
        ty: "Vec<LanguageOption>",
        default: "default_languages()",
        desc: "LTR and RTL choices.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-rtl / data-open",
        values: "present",
        target: "language-switcher-option",
        desc: "RTL script and open markers.",
    }],
    keys: &[KeyRow {
        key: "Escape",
        scope: "language-switcher",
        behavior: "Closes locale popover.",
    }],
    a11y_notes: "Uses aria-haspopup=\"listbox\" and aria-selected on active locale option.",
};

pub const MENUBAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Menubar",
    description: "Desktop-style horizontal menubar coordinating multiple dropdown menus with ArrowLeft/ArrowRight switching.",
    badge: Some("App Bar"),
    styled_code: "use adoreka_kit::ui::menubar;\nrsx! { menubar::Root { menubar::Menu { index: 0, menubar::Trigger { \"File\" } menubar::Popup { menubar::Item { \"Open\" } } } } }",
    headless_code: "// Works with zero CSS.",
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
    styled_code: "use adoreka_kit::ui::mobile_bottom_nav::*;\nrsx! { MobileBottomNav { items, on_select } }",
    headless_code: "// Pure <nav> landmark with zero CSS.",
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
    styled_code: "use adoreka_kit::ui::navbar;\nrsx! { navbar::Root { navbar::Nav { index: 0, navbar::Trigger { \"Docs\" } navbar::Popup { navbar::Item { href: \"/docs\", \"Intro\" } } } } }",
    headless_code: "// Works unstyled without AdorekaStyles.",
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
