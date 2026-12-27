//! Toolbar, global search, per-column filter input, and active filter chip controls.

use adoreka_grid_core::FilterOp;
use dioxus::prelude::*;

use crate::context::use_data_grid_context;

/// Props for [`Toolbar`].
#[derive(Props, Clone, PartialEq)]
pub struct ToolbarProps {
    /// Additional HTML attributes applied to the toolbar container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Toolbar child controls (search, column filters, actions, export button).
    pub children: Element,
}

/// Accessible toolbar container (`role="toolbar"`) rendered above the grid.
#[component]
pub fn Toolbar(props: ToolbarProps) -> Element {
    rsx! {
        div {
            role: "toolbar",
            "data-slot": "data-grid-toolbar",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Search`].
#[derive(Props, Clone, PartialEq)]
pub struct SearchProps {
    /// Placeholder text displayed when the search input is empty.
    #[props(default = "Search...".to_string())]
    pub placeholder: String,
    /// Accessible label for screen readers.
    #[props(default = "Search rows".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes applied to `<input>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Global search input wired directly to [`crate::DataGridContext::set_search`].
#[component]
pub fn Search(props: SearchProps) -> Element {
    let mut ctx = use_data_grid_context();
    let value = ctx.search();

    rsx! {
        input {
            r#type: "search",
            "data-slot": "data-grid-search",
            aria_label: "{props.aria_label}",
            placeholder: "{props.placeholder}",
            value: "{value}",
            oninput: move |e: FormEvent| ctx.set_search(e.value()),
            ..props.attributes,
        }
    }
}

/// Props for [`ColumnFilter`].
#[derive(Props, Clone, PartialEq)]
pub struct ColumnFilterProps {
    /// Target column key to filter.
    pub column_key: &'static str,
    /// Filter comparison operator (defaults to [`FilterOp::Contains`]).
    #[props(default = FilterOp::Contains)]
    pub op: FilterOp,
    /// Placeholder text for the filter input.
    #[props(default = "Filter...".to_string())]
    pub placeholder: String,
    /// Additional HTML attributes applied to `<input>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Per-column filter input wired to [`crate::DataGridContext::set_filter`].
#[component]
pub fn ColumnFilter(props: ColumnFilterProps) -> Element {
    let mut ctx = use_data_grid_context();
    let current =
        ctx.filters.read().get(props.column_key).map(|(_, v)| v.clone()).unwrap_or_default();
    let key = props.column_key;
    let op = props.op.clone();

    rsx! {
        input {
            r#type: "text",
            "data-slot": "data-grid-column-filter",
            aria_label: "Filter {key}",
            placeholder: "{props.placeholder}",
            value: "{current}",
            oninput: move |e: FormEvent| ctx.set_filter(key, op.clone(), e.value()),
            ..props.attributes,
        }
    }
}

/// Props for [`FilterChips`].
#[derive(Props, Clone, PartialEq)]
pub struct FilterChipsProps {
    /// Additional HTML attributes applied to the chips container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Removable chips for active per-column filters plus a "Clear all" button.
#[component]
pub fn FilterChips(props: FilterChipsProps) -> Element {
    let mut ctx = use_data_grid_context();
    let mut active: Vec<(&'static str, FilterOp, String)> =
        ctx.filters.read().iter().map(|(&k, (op, v))| (k, op.clone(), v.clone())).collect();
    if active.is_empty() {
        return rsx! {};
    }
    active.sort_by_key(|(k, _, _)| *k);

    rsx! {
        div {
            "data-slot": "data-grid-filter-chips",
            ..props.attributes,
            for (k, op, v) in active {
                button {
                    key: "{k}",
                    r#type: "button",
                    "data-slot": "data-grid-filter-chip",
                    onclick: move |_| ctx.clear_filter(k),
                    "{k} {op.label()} {v} ×"
                }
            }
            button {
                r#type: "button",
                "data-slot": "data-grid-filter-clear",
                onclick: move |_| ctx.clear_filters(),
                "Clear all"
            }
        }
    }
}
