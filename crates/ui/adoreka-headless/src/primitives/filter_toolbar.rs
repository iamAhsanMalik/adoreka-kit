//! Headless filter-toolbar and pill-group primitives.

use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag};

/// Single pill toggle option rendered inside [`FilterPillGroup`].
#[derive(Debug, Clone, PartialEq)]
pub struct FilterPillOption {
    /// Stable option identifier passed to `on_change`.
    pub id: String,
    /// Visible pill label.
    pub label: String,
    /// Optional decorative icon element.
    pub icon: Option<Element>,
}

impl FilterPillOption {
    /// Creates a new filter pill option.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), icon: None }
    }

    /// Attaches a leading icon element.
    #[must_use]
    pub fn icon(mut self, icon: Element) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Accessible group of mutually exclusive filter toggle pills.
#[component]
pub fn FilterPillGroup(
    /// Pill options rendered in order.
    items: Vec<FilterPillOption>,
    /// Currently active option id.
    active: String,
    /// Accessible name for the pill group.
    #[props(default = "Filter options".to_owned())]
    aria_label: String,
    /// Called with the clicked option's id.
    #[props(default)]
    on_change: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the group element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        div {
            role: "group",
            "aria-label": aria_label,
            "data-slot": "filter-pill-group",
            ..attributes,
            for item in items {
                {
                    let is_active = item.id == active;
                    let item_id = item.id.clone();
                    rsx! {
                        button {
                            key: "{item_id}",
                            r#type: "button",
                            aria_pressed: aria_bool(is_active),
                            "data-slot": "filter-pill",
                            "data-active": data_flag(is_active),
                            onclick: move |_| {
                                if let Some(handler) = on_change {
                                    handler.call(item_id.clone());
                                }
                            },
                            if let Some(icon) = item.icon {
                                span { "data-slot": "filter-pill-icon", aria_hidden: "true", {icon} }
                            }
                            {item.label}
                        }
                    }
                }
            }
        }
    }
}

/// Props for [`FilterToolbar`].
#[derive(Props, Clone, PartialEq)]
pub struct FilterToolbarProps {
    /// Current search query value.
    #[props(default)]
    pub query: String,
    /// Invoked whenever the search input changes.
    #[props(default)]
    pub on_query_change: Option<EventHandler<String>>,
    /// Optional header slot above the filter controls.
    #[props(default)]
    pub header: Option<Element>,
    /// Placeholder text inside the search input.
    #[props(default = "Filter...".to_owned())]
    pub search_placeholder: String,
    /// Optional explicit id for the search input.
    #[props(default)]
    pub search_id: Option<String>,
    /// Accessible label for the search input.
    #[props(default = "Filter items".to_owned())]
    pub search_aria_label: String,
    /// Optional trailing element inside the search box.
    #[props(default)]
    pub search_trailing: Option<Element>,
    /// Primary filter pills rendered inline.
    #[props(default)]
    pub primary_items: Vec<FilterPillOption>,
    /// Active primary filter pill id.
    #[props(default)]
    pub active_primary: String,
    /// Accessible label for the primary pill group.
    #[props(default = "Primary filter".to_owned())]
    pub primary_aria_label: String,
    /// Called when a primary filter pill is selected.
    #[props(default)]
    pub on_primary_change: Option<EventHandler<String>>,
    /// Optional right-aligned toolbar control clusters.
    #[props(default)]
    pub right_clusters: Option<Element>,
    /// Secondary category filter pills.
    #[props(default)]
    pub category_items: Vec<FilterPillOption>,
    /// Active category filter pill id.
    #[props(default)]
    pub active_category: String,
    /// Accessible label for the category pill group.
    #[props(default = "Category filter".to_owned())]
    pub category_aria_label: String,
    /// Called when a category filter pill is selected.
    #[props(default)]
    pub on_category_change: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the outer search landmark.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Composable search and pill-filter toolbar rendered as a `search` landmark.
#[component]
pub fn FilterToolbar(props: FilterToolbarProps) -> Element {
    rsx! {
        div {
            role: "search",
            "data-slot": "filter-toolbar",
            ..props.attributes,
            if let Some(header) = props.header {
                div { "data-slot": "filter-toolbar-header", {header} }
            }
            div {
                "data-slot": "filter-toolbar-row",
                div {
                    "data-slot": "filter-toolbar-search",
                    input {
                        id: props.search_id,
                        r#type: "search",
                        value: props.query,
                        placeholder: props.search_placeholder,
                        "aria-label": props.search_aria_label,
                        "data-slot": "filter-toolbar-input",
                        oninput: move |evt| {
                            if let Some(handler) = props.on_query_change {
                                handler.call(evt.value());
                            }
                        },
                    }
                    if let Some(trailing) = props.search_trailing {
                        span { "data-slot": "filter-toolbar-trailing", {trailing} }
                    }
                }
                if !props.primary_items.is_empty() {
                    FilterPillGroup {
                        items: props.primary_items,
                        active: props.active_primary,
                        aria_label: props.primary_aria_label,
                        on_change: props.on_primary_change,
                    }
                }
                if let Some(right) = props.right_clusters {
                    div { "data-slot": "filter-toolbar-right", {right} }
                }
            }
            if !props.category_items.is_empty() {
                FilterPillGroup {
                    items: props.category_items,
                    active: props.active_category,
                    aria_label: props.category_aria_label,
                    on_change: props.on_category_change,
                }
            }
        }
    }
}
