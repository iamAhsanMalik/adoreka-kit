//! Headless split-button primitive with primary action and menu popup.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{ContentAlign, aria_bool, data_flag, use_unique_id};

/// Single secondary action rendered inside a [`SplitButton`] menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitButtonItem {
    /// Stable identifier passed to `on_select`.
    pub id: String,
    /// Visible menuitem label.
    pub label: String,
    /// Disables the menuitem when `true`.
    pub disabled: bool,
}

impl SplitButtonItem {
    /// Creates an enabled split-button menu item.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), disabled: false }
    }

    /// Marks the menu item as disabled.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Primary action button paired with a keyboard-accessible dropdown menu trigger.
#[component]
pub fn SplitButton(
    /// Visible label for the primary action button.
    label: String,
    /// Secondary menu items rendered when the menu trigger is expanded.
    #[props(default)]
    items: Vec<SplitButtonItem>,
    /// Horizontal alignment of the popup relative to the group.
    #[props(default)]
    align: ContentAlign,
    /// Disables both buttons when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Accessible label for the menu toggle button.
    #[props(default = "More options".to_owned())]
    menu_aria_label: String,
    /// Optional leading icon slot inside the primary button.
    #[props(default)]
    left_icon: Option<Element>,
    /// Called when the primary button is activated.
    #[props(default)]
    on_click: Option<EventHandler<()>>,
    /// Called with the selected item's `id` when a menuitem is activated.
    #[props(default)]
    on_select: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the outer group container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut open = use_signal(|| false);
    let menu_id = use_unique_id()();
    let align_attr = match align {
        ContentAlign::Start => "start",
        ContentAlign::Center => "center",
        ContentAlign::End => "end",
    };

    rsx! {
        div {
            role: "group",
            "data-slot": "split-button",
            "data-open": data_flag(open()),
            "data-align": align_attr,
            "data-disabled": data_flag(disabled),
            onkeydown: move |evt| {
                if evt.key() == Key::Named(NamedKey::Escape) && open() {
                    evt.prevent_default();
                    open.set(false);
                }
            },
            ..attributes,
            button {
                r#type: "button",
                disabled,
                "data-slot": "split-button-primary",
                onclick: move |_| {
                    if !disabled && let Some(handler) = on_click {
                        handler.call(());
                    }
                },
                if let Some(icon) = left_icon {
                    span { "data-slot": "split-button-icon", aria_hidden: "true", {icon} }
                }
                {label}
            }
            button {
                r#type: "button",
                disabled,
                "data-slot": "split-button-trigger",
                "aria-label": menu_aria_label,
                aria_haspopup: "menu",
                aria_expanded: aria_bool(open() && !disabled),
                aria_controls: menu_id.clone(),
                onclick: move |_| {
                    if !disabled {
                        open.set(!open());
                    }
                },
                "▾"
            }
            if open() && !disabled {
                div {
                    id: menu_id.clone(),
                    role: "menu",
                    "data-slot": "split-button-menu",
                    "data-align": align_attr,
                    for item in items {
                        {
                            let item_id = item.id.clone();
                            let item_disabled = item.disabled;
                            rsx! {
                                button {
                                    key: "{item_id}",
                                    r#type: "button",
                                    role: "menuitem",
                                    disabled: item_disabled,
                                    "data-slot": "split-button-item",
                                    onclick: move |_| {
                                        if !item_disabled {
                                            open.set(false);
                                            if let Some(handler) = on_select {
                                                handler.call(item_id.clone());
                                            }
                                        }
                                    },
                                    {item.label}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
