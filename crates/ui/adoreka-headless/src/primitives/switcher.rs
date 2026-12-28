//! Headless searchable workspace/scope switcher listbox primitive.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    RovingState, aria_bool, data_flag, merge_attributes, use_escape_layer,
    use_outside_dismiss_when, use_roving_state, use_unique_id,
};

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
    let root_id = use_unique_id();
    use_sync_explicit_id(root_id, &props.attributes);
    let listbox_id = use_unique_id()();
    let roving = use_roving_state(0);

    use_outside_dismiss_when(root_id, open, move || {
        if open() {
            open.set(false);
        }
    });
    use_escape_layer(open, move || {
        if open() {
            open.set(false);
        }
    });

    let active_label = props
        .options
        .iter()
        .find(|opt| opt.id == props.active_id)
        .map_or_else(|| props.active_id.clone(), |opt| opt.label.clone());
    let filtered = filter_scopes(&props.options, &query());
    roving
        .sync_items(filtered.iter().enumerate().map(|(i, _)| (roving.item_id(i), false)).collect());
    let rid = root_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", rid, None, false)], props.attributes]);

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
            ..merged,
            button {
                r#type: "button",
                "data-slot": "scope-switcher-trigger",
                aria_haspopup: "listbox",
                aria_expanded: aria_bool(open()),
                aria_controls: listbox_id.clone(),
                onclick: move |_| open.set(!open()),
                onkeydown: move |evt| {
                    if open() {
                        match evt.key() {
                            Key::Named(NamedKey::ArrowDown) => {
                                evt.prevent_default();
                                roving.focus_first();
                            }
                            Key::Named(NamedKey::ArrowUp) => {
                                evt.prevent_default();
                                roving.focus_last();
                            }
                            _ => {}
                        }
                    }
                },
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
                        onkeydown: move |evt| match evt.key() {
                            Key::Named(NamedKey::ArrowDown) => {
                                evt.prevent_default();
                                roving.focus_first();
                            }
                            Key::Named(NamedKey::ArrowUp) => {
                                evt.prevent_default();
                                roving.focus_last();
                            }
                            Key::Named(NamedKey::Escape) => {
                                evt.prevent_default();
                                open.set(false);
                            }
                            _ => {}
                        },
                    }
                    div {
                        id: listbox_id.clone(),
                        role: "listbox",
                        "aria-label": props.group_label,
                        "data-slot": "scope-switcher-list",
                        for (idx, opt) in filtered.into_iter().enumerate() {
                            {render_scope_option(idx, opt, &props.active_id, open, query, roving, props.on_select)}
                        }
                    }
                    {render_scope_actions(open, props.create_label, props.on_create, props.secondary_label, props.on_secondary, props.manage_label, props.on_manage)}
                }
            }
        }
    }
}

fn render_scope_option(
    idx: usize,
    opt: ScopeOption,
    active_id: &str,
    mut open: Signal<bool>,
    mut query: Signal<String>,
    roving: RovingState,
    on_select: Option<EventHandler<String>>,
) -> Element {
    let selected = opt.id == active_id;
    let opt_id = opt.id.clone();
    let dom_id = roving.item_id(idx);
    let tab_index = if roving.is_tab_stop(idx) { "0" } else { "-1" };
    rsx! {
        button {
            key: "{opt_id}",
            id: "{dom_id}",
            r#type: "button",
            role: "option",
            aria_selected: aria_bool(selected),
            tabindex: "{tab_index}",
            "data-slot": "scope-switcher-option",
            onmounted: move |evt| roving.register_mounted(idx, evt.data()),
            onfocus: move |_| roving.set_focused(idx),
            onkeydown: move |evt| handle_listbox_key(&evt, idx, roving, open),
            onclick: move |_| {
                open.set(false);
                query.set(String::new());
                if let Some(handler) = on_select {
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

fn handle_listbox_key(
    evt: &KeyboardEvent,
    idx: usize,
    roving: RovingState,
    mut open: Signal<bool>,
) {
    match evt.key() {
        Key::Named(NamedKey::ArrowDown) => {
            evt.prevent_default();
            roving.focus_move(idx, 1, true);
        }
        Key::Named(NamedKey::ArrowUp) => {
            evt.prevent_default();
            roving.focus_move(idx, -1, true);
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            roving.focus_first();
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            roving.focus_last();
        }
        Key::Named(NamedKey::Escape) => {
            evt.prevent_default();
            open.set(false);
        }
        _ => {}
    }
}

fn render_scope_actions(
    mut open: Signal<bool>,
    create_label: Option<String>,
    on_create: Option<EventHandler<()>>,
    secondary_label: Option<String>,
    on_secondary: Option<EventHandler<()>>,
    manage_label: Option<String>,
    on_manage: Option<EventHandler<()>>,
) -> Element {
    rsx! {
        div { "data-slot": "scope-switcher-actions",
            if let Some(label) = create_label {
                button { r#type: "button", "data-slot": "scope-switcher-create",
                    onclick: move |_| { open.set(false); if let Some(h) = on_create { h.call(()); } },
                    {label}
                }
            }
            if let Some(label) = secondary_label {
                button { r#type: "button", "data-slot": "scope-switcher-secondary",
                    onclick: move |_| { open.set(false); if let Some(h) = on_secondary { h.call(()); } },
                    {label}
                }
            }
            if let Some(label) = manage_label {
                button { r#type: "button", "data-slot": "scope-switcher-manage",
                    onclick: move |_| { open.set(false); if let Some(h) = on_manage { h.call(()); } },
                    {label}
                }
            }
        }
    }
}
