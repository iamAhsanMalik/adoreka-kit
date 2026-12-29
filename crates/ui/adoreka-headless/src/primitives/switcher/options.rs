//! Option model, filtering helper, and popup row renderers for [`super::ScopeSwitcher`].

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::ScopeCloseCtx;
use crate::core::{RovingState, aria_bool};

/// Single workspace, tenant, or site entry inside [`super::ScopeSwitcher`].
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
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return options.to_vec();
    }
    options
        .iter()
        .filter(|opt| {
            opt.label.to_lowercase().contains(&needle)
                || opt.domain.as_deref().is_some_and(|d| d.to_lowercase().contains(&needle))
                || opt.meta.as_deref().is_some_and(|m| m.to_lowercase().contains(&needle))
        })
        .cloned()
        .collect()
}

pub(super) fn render_scope_option(
    idx: usize,
    opt: ScopeOption,
    active_id: &str,
    close: ScopeCloseCtx,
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
            onkeydown: move |evt| handle_listbox_key(&evt, idx, roving, close),
            onclick: move |_| {
                query.set(String::new());
                close.close_and_restore();
                if let Some(handler) = on_select { handler.call(opt_id.clone()); }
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

fn handle_listbox_key(evt: &KeyboardEvent, idx: usize, roving: RovingState, close: ScopeCloseCtx) {
    let Key::Named(key) = evt.key() else { return };
    if matches!(key, NamedKey::ArrowDown | NamedKey::ArrowUp | NamedKey::Home | NamedKey::End) {
        evt.prevent_default();
    }
    match key {
        NamedKey::ArrowDown => {
            let _ = roving.focus_move(idx, 1, true);
        }
        NamedKey::ArrowUp => {
            let _ = roving.focus_move(idx, -1, true);
        }
        NamedKey::Home => {
            let _ = roving.focus_first();
        }
        NamedKey::End => {
            let _ = roving.focus_last();
        }
        #[cfg(not(target_arch = "wasm32"))]
        NamedKey::Escape => {
            evt.prevent_default();
            close.close_and_restore();
        }
        _ => {
            #[cfg(target_arch = "wasm32")]
            let _ = close;
        }
    }
}

pub(super) fn render_scope_actions(
    close: ScopeCloseCtx,
    create_label: Option<String>,
    on_create: Option<EventHandler<()>>,
    secondary_label: Option<String>,
    on_secondary: Option<EventHandler<()>>,
    manage_label: Option<String>,
    on_manage: Option<EventHandler<()>>,
) -> Element {
    if create_label.is_none() && secondary_label.is_none() && manage_label.is_none() {
        return rsx! {};
    }
    rsx! {
        div { "data-slot": "scope-switcher-actions",
            if let Some(label) = create_label {
                button { r#type: "button", "data-slot": "scope-switcher-create",
                    onclick: move |_| { close.close_and_restore(); if let Some(h) = on_create { h.call(()); } },
                    {label}
                }
            }
            if let Some(label) = secondary_label {
                button { r#type: "button", "data-slot": "scope-switcher-secondary",
                    onclick: move |_| { close.close_and_restore(); if let Some(h) = on_secondary { h.call(()); } },
                    {label}
                }
            }
            if let Some(label) = manage_label {
                button { r#type: "button", "data-slot": "scope-switcher-manage",
                    onclick: move |_| { close.close_and_restore(); if let Some(h) = on_manage { h.call(()); } },
                    {label}
                }
            }
        }
    }
}
