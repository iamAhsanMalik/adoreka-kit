//! Toolbar, global search, per-column filter input, active filter chips, and column chooser.

use adoreka_grid_core::{FilterOp, Key};
use dioxus::prelude::*;

use crate::context::{cell_value_label, use_data_grid_context};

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
    #[props(into)]
    pub column_key: Key,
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
    let current = ctx
        .filters
        .read()
        .iter()
        .find(|f| f.key.as_ref() == props.column_key.as_ref() && f.op == props.op)
        .map(|f| cell_value_label(&f.value))
        .unwrap_or_default();
    let key = props.column_key;
    let key_input = key.clone();
    let op = props.op;

    rsx! {
        input {
            r#type: "text",
            "data-slot": "data-grid-column-filter",
            aria_label: "Filter {key}",
            placeholder: "{props.placeholder}",
            value: "{current}",
            oninput: move |e: FormEvent| ctx.set_filter(key_input.clone(), op.clone(), e.value()),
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
    let active: Vec<(usize, String, String, String)> = ctx
        .filters
        .read()
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let val_label = if f.op == FilterOp::In && !f.values.is_empty() {
                f.values.iter().map(cell_value_label).collect::<Vec<_>>().join(", ")
            } else {
                cell_value_label(&f.value)
            };
            (i, f.key.to_string(), f.op.label().to_string(), val_label)
        })
        .collect();
    if active.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            "data-slot": "data-grid-filter-chips",
            ..props.attributes,
            for (idx, k, op_lbl, v) in active {
                button {
                    key: "{idx}-{k}",
                    r#type: "button",
                    "data-slot": "data-grid-filter-chip",
                    onclick: move |_| ctx.remove_filter_at(idx),
                    "{k} {op_lbl} {v} ×"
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

/// Props for [`ColumnChooser`].
#[derive(Props, Clone, PartialEq)]
pub struct ColumnChooserProps {
    /// Ordered `(column_key, column_label)` pairs offered as visibility toggles.
    pub columns: Vec<(Key, Key)>,
    /// Additional HTML attributes applied to the chooser container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Accessible group of checkboxes toggling column visibility inside [`crate::DataGridContext`].
#[component]
pub fn ColumnChooser(props: ColumnChooserProps) -> Element {
    let mut ctx = use_data_grid_context();

    rsx! {
        div {
            role: "group",
            aria_label: "Toggle columns",
            "data-slot": "data-grid-column-chooser",
            ..props.attributes,
            for (key, label) in props.columns {
                {
                    let visible = !ctx.is_column_hidden(key.as_ref());
                    let key_toggle = key.clone();
                    rsx! {
                        label {
                            key: "{key}",
                            "data-slot": "data-grid-column-chooser-item",
                            input {
                                r#type: "checkbox",
                                checked: visible,
                                onchange: move |_| ctx.toggle_column_visibility(key_toggle.clone()),
                            }
                            span { "{label}" }
                        }
                    }
                }
            }
        }
    }
}
