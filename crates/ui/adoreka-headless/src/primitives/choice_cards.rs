//! Headless choice-cards radiogroup primitive with roving keyboard navigation.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{RovingState, aria_bool, data_flag, use_roving_state};

/// Single selectable option card inside [`ChoiceCards`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceCardOption {
    /// Option value emitted via `on_change`.
    pub value: String,
    /// Card headline text.
    pub title: String,
    /// Optional supporting copy.
    pub description: Option<String>,
    /// Optional badge label (for example `"Popular"`).
    pub badge: Option<String>,
    /// Disables selection of this option when `true`.
    pub disabled: bool,
}

impl ChoiceCardOption {
    /// Creates an enabled choice card option.
    #[must_use]
    pub fn new(value: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            title: title.into(),
            description: None,
            badge: None,
            disabled: false,
        }
    }

    /// Sets the supporting description text.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the badge label.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Disables this option card when `true`.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Accessible card-style radiogroup supporting Arrow, Home, and End navigation.
#[component]
pub fn ChoiceCards(
    /// Available option cards.
    options: Vec<ChoiceCardOption>,
    /// Currently selected option value.
    value: String,
    /// Preferred column count emitted via `data-columns`.
    #[props(default = 2)]
    columns: u8,
    /// Disables all option cards when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Accessible name for the radiogroup.
    #[props(default = "Choose an option".to_owned())]
    aria_label: String,
    /// Invoked with the newly selected option value.
    #[props(default)]
    on_change: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the radiogroup container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let active_idx = options.iter().position(|opt| opt.value == value).unwrap_or(0);
    let active_disabled = disabled || options.get(active_idx).is_none_or(|opt| opt.disabled);
    let fallback_idx = if active_disabled {
        options.iter().position(|opt| !disabled && !opt.disabled).unwrap_or(active_idx)
    } else {
        active_idx
    };
    let values: Vec<String> = options.iter().map(|opt| opt.value.clone()).collect();
    let disabled_flags: Vec<bool> = options.iter().map(|opt| disabled || opt.disabled).collect();
    let roving: RovingState = use_roving_state(fallback_idx);
    let item_ids: Vec<String> = (0..options.len()).map(|i| roving.item_id(i)).collect();
    let entries: Vec<(String, bool)> = options
        .iter()
        .zip(item_ids.iter())
        .map(|(opt, id)| (id.clone(), disabled || opt.disabled))
        .collect();
    roving.sync_items(entries);
    use_effect(use_reactive!(|(active_idx, active_disabled)| {
        if !active_disabled {
            roving.set_focused(active_idx);
        }
    }));
    let roving_base_ids = item_ids;

    rsx! {
        div {
            role: "radiogroup",
            "aria-label": aria_label,
            aria_disabled: aria_bool(disabled),
            "data-slot": "choice-cards",
            "data-columns": "{columns}",
            "data-disabled": data_flag(disabled),
            onkeydown: move |evt| {
                if disabled || values.is_empty() {
                    return;
                }
                let current_idx = *roving.focused_index.peek();
                let next_idx = match evt.key() {
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => {
                        Some(roving.focus_move(current_idx, 1, true))
                    }
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => {
                        Some(roving.focus_move(current_idx, -1, true))
                    }
                    Key::Named(NamedKey::Home) => Some(roving.focus_first()),
                    Key::Named(NamedKey::End) => Some(roving.focus_last()),
                    _ => None,
                };
                if let Some(idx) = next_idx {
                    evt.prevent_default();
                    let target_disabled = disabled_flags.get(idx).copied().unwrap_or(true);
                    if !target_disabled
                        && let Some(handler) = on_change
                        && let Some(val) = values.get(idx)
                    {
                        handler.call(val.clone());
                    }
                }
            },
            ..attributes,
            for (idx, opt) in options.into_iter().enumerate() {
                {
                    let selected = opt.value == value;
                    let is_disabled = disabled || opt.disabled;
                    let opt_value = opt.value.clone();
                    let btn_id = roving_base_ids.get(idx).cloned().unwrap_or_default();
                    let tab_index = if !is_disabled && roving.is_tab_stop(idx) { 0 } else { -1 };
                    rsx! {
                        button {
                            key: "{opt_value}",
                            id: "{btn_id}",
                            r#type: "button",
                            role: "radio",
                            tabindex: "{tab_index}",
                            disabled: is_disabled,
                            aria_checked: aria_bool(selected),
                            "data-slot": "choice-card",
                            "data-selected": data_flag(selected),
                            "data-disabled": data_flag(is_disabled),
                            onmounted: move |evt| roving.register_mounted(idx, evt.data()),
                            onfocus: move |_| roving.set_focused(idx),
                            onclick: move |_| {
                                if !is_disabled && let Some(handler) = on_change {
                                    roving.set_focused(idx);
                                    handler.call(opt_value.clone());
                                }
                            },
                            span { "data-slot": "choice-card-title", {opt.title} }
                            if let Some(badge) = opt.badge {
                                span { "data-slot": "choice-card-badge", {badge} }
                            }
                            if let Some(desc) = opt.description {
                                span { "data-slot": "choice-card-description", {desc} }
                            }
                        }
                    }
                }
            }
        }
    }
}
