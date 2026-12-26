//! Headless searchable workspace/scope switcher listbox primitive.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_unique_id};

/// Single workspace, tenant, or site entry inside [`ScopeSwitcher`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeOption {
    /// Stable scope identifier passed to `on_select`.
    pub id: String,
    /// Primary display name.
    pub label: String,
    /// Optional metadata label (for example plan or member count).
    pub meta: Option<String>,
    /// Optional domain or slug string.
    pub domain: Option<String>,
}

impl ScopeOption {
    /// Creates a new scope option.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), meta: None, domain: None }
    }

    /// Sets the metadata label.
    #[must_use]
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Sets the domain or slug label.
    #[must_use]
    pub fn domain(mut self, domain: impl Into<String>) -> Self {
        self.domain = Some(domain.into());
        self
    }
}

/// Filters scope options case-insensitively by label, domain, or metadata.
#[must_use]
pub fn filter_scopes(options: &[ScopeOption], query: &str) -> Vec<ScopeOption> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return options.to_vec();
    }
    options
        .iter()
        .filter(|opt| {
            opt.label.to_ascii_lowercase().contains(&needle)
                || opt.domain.as_deref().is_some_and(|d| d.to_ascii_lowercase().contains(&needle))
                || opt.meta.as_deref().is_some_and(|m| m.to_ascii_lowercase().contains(&needle))
        })
        .cloned()
        .collect()
}

/// Props for [`ScopeSwitcher`].
#[derive(Props, Clone, PartialEq)]
pub struct ScopeSwitcherProps {
    /// Available scopes to choose from.
    pub options: Vec<ScopeOption>,
    /// Currently active scope identifier.
    pub active_id: String,
    /// Heading label for the listbox group.
    #[props(default = "Workspaces".to_owned())]
    pub group_label: String,
    /// Placeholder text inside the search input.
    #[props(default = "Filter workspaces...".to_owned())]
    pub search_placeholder: String,
    /// Optional primary footer action label (for example `"New workspace"`).
    #[props(default)]
    pub create_label: Option<String>,
    /// Optional secondary footer action label.
    #[props(default)]
    pub secondary_label: Option<String>,
    /// Optional management footer action label.
    #[props(default)]
    pub manage_label: Option<String>,
    /// Starts with the popup expanded when `true`.
    #[props(default = false)]
    pub default_open: bool,
    /// Invoked with the selected scope id.
    #[props(default)]
    pub on_select: Option<EventHandler<String>>,
    /// Invoked when the create footer action is clicked.
    #[props(default)]
    pub on_create: Option<EventHandler<()>>,
    /// Invoked when the secondary footer action is clicked.
    #[props(default)]
    pub on_secondary: Option<EventHandler<()>>,
    /// Invoked when the manage footer action is clicked.
    #[props(default)]
    pub on_manage: Option<EventHandler<()>>,
    /// Additional attributes forwarded to the outer container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Searchable scope/workspace selector with `listbox` popup semantics.
#[component]
pub fn ScopeSwitcher(props: ScopeSwitcherProps) -> Element {
    let mut open = use_signal(|| props.default_open);
    let mut query = use_signal(String::new);
    let listbox_id = use_unique_id()();

    let active_label = props
        .options
        .iter()
        .find(|opt| opt.id == props.active_id)
        .map_or_else(|| props.active_id.clone(), |opt| opt.label.clone());
    let filtered = filter_scopes(&props.options, &query());

    rsx! {
        div {
            "data-slot": "scope-switcher",
            "data-open": data_flag(open()),
            onkeydown: move |evt| {
                if evt.key() == Key::Named(NamedKey::Escape) && open() {
                    evt.prevent_default();
                    open.set(false);
                }
            },
            ..props.attributes,
            button {
                r#type: "button",
                "data-slot": "scope-switcher-trigger",
                aria_haspopup: "listbox",
                aria_expanded: aria_bool(open()),
                aria_controls: listbox_id.clone(),
                onclick: move |_| open.set(!open()),
                {active_label}
            }
            if open() {
                div {
                    "data-slot": "scope-switcher-popover",
                    input {
                        r#type: "search",
                        value: query(),
                        placeholder: props.search_placeholder,
                        "aria-label": props.group_label.clone(),
                        "data-slot": "scope-switcher-search",
                        oninput: move |evt| query.set(evt.value()),
                    }
                    div {
                        id: listbox_id.clone(),
                        role: "listbox",
                        "aria-label": props.group_label,
                        "data-slot": "scope-switcher-list",
                        for opt in filtered {
                            {
                                let selected = opt.id == props.active_id;
                                let opt_id = opt.id.clone();
                                rsx! {
                                    button {
                                        key: "{opt_id}",
                                        r#type: "button",
                                        role: "option",
                                        aria_selected: aria_bool(selected),
                                        "data-slot": "scope-switcher-option",
                                        onclick: move |_| {
                                            open.set(false);
                                            query.set(String::new());
                                            if let Some(handler) = props.on_select {
                                                handler.call(opt_id.clone());
                                            }
                                        },
                                        span { "data-slot": "scope-switcher-label", {opt.label} }
                                        if let Some(domain) = opt.domain {
                                            span { "data-slot": "scope-switcher-domain", {domain} }
                                        }
                                        if let Some(meta) = opt.meta {
                                            span { "data-slot": "scope-switcher-meta", {meta} }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div {
                        "data-slot": "scope-switcher-actions",
                        if let Some(label) = props.create_label {
                            button {
                                r#type: "button",
                                "data-slot": "scope-switcher-create",
                                onclick: move |_| {
                                    open.set(false);
                                    if let Some(handler) = props.on_create {
                                        handler.call(());
                                    }
                                },
                                {label}
                            }
                        }
                        if let Some(label) = props.secondary_label {
                            button {
                                r#type: "button",
                                "data-slot": "scope-switcher-secondary",
                                onclick: move |_| {
                                    open.set(false);
                                    if let Some(handler) = props.on_secondary {
                                        handler.call(());
                                    }
                                },
                                {label}
                            }
                        }
                        if let Some(label) = props.manage_label {
                            button {
                                r#type: "button",
                                "data-slot": "scope-switcher-manage",
                                onclick: move |_| {
                                    open.set(false);
                                    if let Some(handler) = props.on_manage {
                                        handler.call(());
                                    }
                                },
                                {label}
                            }
                        }
                    }
                }
            }
        }
    }
}
