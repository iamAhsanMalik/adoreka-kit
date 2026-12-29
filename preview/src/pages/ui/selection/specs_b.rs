//! Static API specs for Selection & Search (part 2: `search_field`, `select`, `tag_group`, `tag_input`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const SEARCH_FIELD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Search Field",
    description: "Composable search box supporting plain (no icon), icon start/end, built-in filter/scope start/end, Inline vs Attached scope styles, ScopeCombobox, Shortcut, Clear, Spinner, and grouped Dropdown suggestions.",
    badge: Some("All variants"),
    styled_code: r#"use adoreka_kit::ui::search_field::{self, FilterPosition, IconPosition, ScopeStyle};
use dioxus::prelude::*;

#[component]
pub fn ScopedSearchField() -> Element {
    rsx! {
        search_field::Root {
            value: None,
            icon_position: IconPosition::Start,
            filter_position: FilterPosition::Start,
            scope_style: ScopeStyle::Attached,
            search_field::Control {
                search_field::Scope { "Docs" }
                search_field::Input { placeholder: "Search components…" }
                search_field::Clear { "×" }
                search_field::Shortcut { "⌘K" }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::search_field;
use dioxus::prelude::*;

#[component]
pub fn HeadlessSearchField() -> Element {
    rsx! {
        search_field::Root { value: None,
            search_field::Control {
                search_field::Input { placeholder: "Search…" }
            }
        }
    }
}"#,
    anatomy: "search_field::Root { Control { Scope {} | ScopeCombobox {} Input {} Spinner {} Clear {} Shortcut {} } Dropdown { Group { GroupLabel {} Option {} } Empty {} } }",
    parts: &[
        PartRow {
            name: "search_field::Root",
            role: "div",
            desc: "Provides query, open state, disabled signal, and placement data attributes.",
        },
        PartRow {
            name: "search_field::Control",
            role: "div",
            desc: "Flex row grouping input, optional icon, scope/filter, clear, spinner, and shortcut.",
        },
        PartRow {
            name: "search_field::Scope / ScopeCombobox",
            role: "span/div",
            desc: "Built-in static or interactive filter/scope slot placed Start or End.",
        },
        PartRow {
            name: "search_field::Input",
            role: "combobox",
            desc: "Native type=\"search\" input with aria-expanded and aria-controls.",
        },
        PartRow {
            name: "search_field::Clear / Spinner / Shortcut",
            role: "button/status/kbd",
            desc: "Clear query button, loading indicator, and keyboard shortcut hint.",
        },
        PartRow {
            name: "search_field::Dropdown / Group / GroupLabel / Option / Empty",
            role: "listbox/group/option",
            desc: "Grouped suggestion popup and empty state.",
        },
    ],
    props: &[
        PropRow {
            name: "value / default_value",
            ty: "ReadSignal<Option<String>> / String",
            default: "None / \"\"",
            desc: "Controlled or uncontrolled query text.",
        },
        PropRow {
            name: "icon_position",
            ty: "IconPosition",
            default: "Start",
            desc: "Places search icon token Start (left) or End (right).",
        },
        PropRow {
            name: "filter_position",
            ty: "FilterPosition",
            default: "Start",
            desc: "Places filter/scope slot Start (left) or End (right).",
        },
        PropRow {
            name: "scope_style",
            ty: "ScopeStyle",
            default: "Inline",
            desc: "Inline subtle pill or Attached segmented divider inside control.",
        },
        PropRow {
            name: "disabled",
            ty: "ReadSignal<bool>",
            default: "false",
            desc: "Disables input and clear action.",
        },
    ],
    variants_info: &[
        PropRow {
            name: "IconPosition",
            ty: "enum",
            default: "Start",
            desc: "Start | End (omit icon child for plain search box)",
        },
        PropRow {
            name: "FilterPosition",
            ty: "enum",
            default: "Start",
            desc: "Start | End (omit Scope child for unfiltered search)",
        },
        PropRow { name: "ScopeStyle", ty: "enum", default: "Inline", desc: "Inline | Attached" },
    ],
    data_attrs: &[
        DataAttrRow {
            attr: "data-icon-position",
            values: "start | end",
            target: "search-field",
            desc: "Icon placement token.",
        },
        DataAttrRow {
            attr: "data-filter-position",
            values: "start | end",
            target: "search-field",
            desc: "Filter placement token.",
        },
        DataAttrRow {
            attr: "data-scope-style",
            values: "inline | attached",
            target: "search-field",
            desc: "Scope presentation token.",
        },
        DataAttrRow {
            attr: "data-slot",
            values: "search-field | -control | -scope | -scope-combobox | -input | -clear | -spinner | -shortcut | -dropdown | -group | -group-label | -option | -empty",
            target: "all parts",
            desc: "13 stable styling slots.",
        },
    ],
    keys: &[
        KeyRow {
            key: "Focus / Input",
            scope: "search-field-input",
            behavior: "Opens suggestion listbox and updates query.",
        },
        KeyRow {
            key: "Enter / Space",
            scope: "search-field-clear",
            behavior: "Clears current query value.",
        },
    ],
    a11y_notes: "Input emits type=\"search\", role=\"combobox\", aria-expanded, and aria-controls linked to Dropdown (role=\"listbox\"). Spinner announces via role=\"status\". Clear button maintains min 2rem × 2rem target size (WCAG 2.5.8).",
};
