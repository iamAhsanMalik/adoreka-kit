//! Static API specs for Selection & Search (part 1b: `FilterToolbar`, Listbox).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const FILTER_TOOLBAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Filter Toolbar",
    description: "Composable role=\"search\" landmark pairing a search input, primary pill filters, secondary category pills, and right-aligned clusters.",
    badge: Some("Search"),
    styled_code: r#"use adoreka_kit::ui::filter_toolbar::{FilterPillOption, FilterToolbar};
use dioxus::prelude::*;

#[component]
pub fn CatalogFilterToolbar() -> Element {
    let mut query = use_signal(String::new);
    let mut active = use_signal(|| "all".to_owned());
    rsx! {
        FilterToolbar {
            query: query.read().clone(),
            on_query_change: move |v| query.set(v),
            search_placeholder: "Filter primitives…",
            primary_items: vec![
                FilterPillOption::new("all", "All"),
                FilterPillOption::new("stable", "Stable"),
            ],
            active_primary: active.read().clone(),
            on_primary_change: move |v| active.set(v),
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::filter_toolbar::{FilterPillOption, FilterToolbar};
use dioxus::prelude::*;

#[component]
pub fn HeadlessFilterToolbar() -> Element {
    let mut query = use_signal(String::new);
    rsx! {
        FilterToolbar {
            query: query.read().clone(),
            on_query_change: move |v| query.set(v),
            primary_items: vec![FilterPillOption::new("all", "All")],
            active_primary: "all".to_owned(),
            on_primary_change: move |_| {},
        }
    }
}"#,
    anatomy: "FilterToolbar { header, search, FilterPillGroup(primary), right_clusters, FilterPillGroup(category) }",
    parts: &[
        PartRow {
            name: "FilterToolbar",
            role: "search",
            desc: "Search landmark coordinating query and pill groups.",
        },
        PartRow {
            name: "FilterPillGroup",
            role: "group",
            desc: "Mutually exclusive aria-pressed pill buttons.",
        },
    ],
    props: &[
        PropRow {
            name: "primary_items / category_items",
            ty: "Vec<FilterPillOption>",
            default: "[]",
            desc: "Pill options with optional icons.",
        },
        PropRow {
            name: "on_query_change",
            ty: "Option<EventHandler<String>>",
            default: "None",
            desc: "Fired on search input.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-active",
        values: "present",
        target: "filter-pill",
        desc: "Active pill state.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "filter-pill",
        behavior: "Activates selected filter pill.",
    }],
    a11y_notes: "Uses role=\"search\", labelled pill groups, and aria-pressed toggle states.",
};

pub const LISTBOX_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Listbox",
    description: "Single- and multi-select listbox container supporting vertical and horizontal orientations with roving tabindex.",
    badge: Some("S / M"),
    styled_code: r#"use adoreka_kit::ui::listbox;
use dioxus::prelude::*;

#[component]
pub fn ColorListbox() -> Element {
    rsx! {
        listbox::Root::<String> {
            aria_label: "Colors",
            multiple: true,
            horizontal: true,
            default_value: vec!["r".to_owned(), "g".to_owned()],
            listbox::Option { index: 0, value: "r".to_owned(), "Red" }
            listbox::Option { index: 1, value: "g".to_owned(), "Green" }
            listbox::Option { index: 2, value: "b".to_owned(), "Blue" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::listbox;
use dioxus::prelude::*;

#[component]
pub fn HeadlessListbox() -> Element {
    rsx! {
        listbox::Root::<String> { aria_label: "Options",
            listbox::Option { index: 0, value: "a".to_owned(), "Alpha" }
            listbox::Option { index: 1, value: "b".to_owned(), "Beta" }
        }
    }
}"#,
    anatomy: "listbox::Root<T> { multiple, horizontal, listbox::Option { index, value, disabled } }",
    parts: &[
        PartRow {
            name: "listbox::Root<T>",
            role: "listbox",
            desc: "Manages selection list and orientation.",
        },
        PartRow {
            name: "listbox::Option<T>",
            role: "option",
            desc: "Selectable option with roving focus.",
        },
    ],
    props: &[
        PropRow {
            name: "multiple",
            ty: "bool",
            default: "false",
            desc: "Enables multi-selection.",
        },
        PropRow {
            name: "horizontal",
            ty: "bool",
            default: "false",
            desc: "Switches ArrowLeft/Right navigation.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-orientation",
        values: "selected|unselected / vertical|horizontal",
        target: "listbox/option",
        desc: "State tokens.",
    }],
    keys: &[KeyRow {
        key: "Arrow keys / Home / End",
        scope: "listbox-option",
        behavior: "Moves roving focus.",
    }],
    a11y_notes: "Sets aria-multiselectable, aria-orientation, and aria-selected.",
};
