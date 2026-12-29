//! Static API specs for Navigation & Menus (part 1: first 6 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const BREADCRUMB_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Breadcrumb",
    description: "Semantic <nav aria-label=\"Breadcrumb\"> trail with Link, terminal Page (aria-current=\"page\"), decorative Separator, and Ellipsis.",
    badge: Some("ARIA"),
    styled_code: r##"use adoreka_kit::ui::breadcrumb;
use dioxus::prelude::*;

#[component]
pub fn DocsBreadcrumb() -> Element {
    rsx! {
        breadcrumb::Root {
            breadcrumb::List {
                breadcrumb::Item { breadcrumb::Link { href: "#/docs", "Docs" } }
                breadcrumb::Separator { "/" }
                breadcrumb::Item { breadcrumb::Ellipsis {} }
                breadcrumb::Separator { "/" }
                breadcrumb::Item { breadcrumb::Page { "Breadcrumb" } }
            }
        }
    }
}"##,
    headless_code: r#"use adoreka_kit::ui::breadcrumb;
use dioxus::prelude::*;

#[component]
pub fn HeadlessBreadcrumb() -> Element {
    rsx! {
        breadcrumb::Root {
            breadcrumb::List {
                breadcrumb::Item { breadcrumb::Link { href: "/", "Home" } }
                breadcrumb::Separator { "/" }
                breadcrumb::Item { breadcrumb::Page { "Current" } }
            }
        }
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::dropdown_menu;
use dioxus::prelude::*;

#[component]
pub fn ActionsDropdown() -> Element {
    let mut last = use_signal(|| "None".to_owned());
    rsx! {
        dropdown_menu::Root { open: None,
            dropdown_menu::Trigger { "Actions ▾" }
            dropdown_menu::Popup {
                dropdown_menu::Item { index: 0, value: "edit", on_select: move |_| last.set("Edit".to_owned()), "Edit" }
                dropdown_menu::Item { index: 1, value: "archive", disabled: true, "Archive (Disabled)" }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::dropdown_menu;
use dioxus::prelude::*;

#[component]
pub fn HeadlessDropdown() -> Element {
    rsx! {
        dropdown_menu::Root { open: None,
            dropdown_menu::Trigger { "Actions" }
            dropdown_menu::Popup {
                dropdown_menu::Item { index: 0, value: "edit", "Edit" }
            }
        }
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::language_switcher::{LanguageOption, LanguageSwitcher};
use dioxus::prelude::*;

#[component]
pub fn LocalePicker() -> Element {
    let mut lang = use_signal(|| "en".to_owned());
    let options = vec![
        LanguageOption::new("en", "English"),
        LanguageOption::new("ar", "العربية").rtl(true),
    ];
    rsx! {
        LanguageSwitcher {
            value: lang.read().clone(),
            options,
            on_change: move |next| lang.set(next),
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::language_switcher::LanguageSwitcher;
use dioxus::prelude::*;

#[component]
pub fn HeadlessLanguageSwitcher() -> Element {
    let mut lang = use_signal(|| "en".to_owned());
    rsx! { LanguageSwitcher { value: lang.read().clone(), on_change: move |v| lang.set(v) } }
}"#,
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
