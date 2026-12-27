//! Headless confirmation alert-dialog primitive.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    aria_bool, data_flag, use_escape_layer, use_focus_trap, use_outside_scroll_lock, use_unique_id,
};

/// Semantic intent tone emitted via `data-tone` on [`ConfirmDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConfirmTone {
    /// Standard confirmation action.
    #[default]
    Neutral,
    /// Destructive or irreversible action.
    Danger,
    /// Caution-level action requiring attention.
    Warning,
}

impl ConfirmTone {
    /// Returns the canonical lowercase tone token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Danger => "danger",
            Self::Warning => "warning",
        }
    }
}

/// Modal confirmation dialog with `alertdialog` semantics and keyboard Escape dismissal.
#[component]
pub fn ConfirmDialog(
    /// Controls whether the dialog is rendered.
    open: bool,
    /// Accessible heading displayed inside the dialog.
    title: String,
    /// Optional explanatory body copy.
    #[props(default)]
    description: Option<String>,
    /// Label for the primary confirmation button. Defaults to `"Confirm"`.
    #[props(default)]
    confirm_label: Option<String>,
    /// Label for the cancel button. Defaults to `"Cancel"`.
    #[props(default)]
    cancel_label: Option<String>,
    /// Semantic intent tone.
    #[props(default)]
    tone: ConfirmTone,
    /// Marks actions busy and disabled while an async request runs.
    #[props(default = false)]
    loading: bool,
    /// Called when the user confirms the action.
    #[props(default)]
    on_confirm: Option<EventHandler<()>>,
    /// Called when the user cancels or presses Escape.
    #[props(default)]
    on_cancel: Option<EventHandler<()>>,
    /// Additional attributes forwarded to the dialog surface.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Optional custom body content rendered beneath the description.
    #[props(default)]
    children: Element,
) -> Element {
    let title_id = use_unique_id()();
    let desc_id = use_unique_id()();
    let dialog_id = use_unique_id();
    let mut open_sig = use_signal(|| open);
    let mut loading_sig = use_signal(|| loading);
    use_effect(use_reactive!(|(open, loading)| {
        if *open_sig.peek() != open {
            open_sig.set(open);
        }
        if *loading_sig.peek() != loading {
            loading_sig.set(loading);
        }
    }));
    use_escape_layer(open_sig, move || {
        if open_sig()
            && !loading_sig()
            && let Some(handler) = on_cancel
        {
            handler.call(());
        }
    });
    use_focus_trap(dialog_id, open_sig);
    use_outside_scroll_lock(dialog_id, open_sig);

    if !open {
        return rsx! {};
    }
    let did = dialog_id.read().clone();

    let has_desc = description.is_some();
    let confirm_text = confirm_label.unwrap_or_else(|| "Confirm".to_owned());
    let cancel_text = cancel_label.unwrap_or_else(|| "Cancel".to_owned());

    rsx! {
        div {
            "data-slot": "confirm-dialog-portal",
            div {
                role: "presentation",
                "data-slot": "confirm-dialog-backdrop",
                "data-tone": tone.as_str(),
                onclick: move |_| {
                    if !loading && let Some(handler) = on_cancel {
                        handler.call(());
                    }
                },
                onkeydown: move |evt| {
                    if evt.key() == Key::Named(NamedKey::Escape) && !loading {
                        evt.prevent_default();
                        if let Some(handler) = on_cancel {
                            handler.call(());
                        }
                    }
                },
            }
            div {
                id: "{did}",
                role: "alertdialog",
                aria_modal: aria_bool(true),
                aria_labelledby: title_id.clone(),
                aria_describedby: has_desc.then_some(desc_id.clone()),
                aria_busy: aria_bool(loading),
                "data-slot": "confirm-dialog",
                "data-tone": tone.as_str(),
                "data-loading": data_flag(loading),
                onkeydown: move |evt| {
                    if evt.key() == Key::Named(NamedKey::Escape) && !loading {
                        evt.prevent_default();
                        if let Some(handler) = on_cancel {
                            handler.call(());
                        }
                    }
                },
                ..attributes,
                h2 { id: title_id, "data-slot": "confirm-dialog-title", {title} }
                if let Some(desc) = description {
                    p { id: desc_id.clone(), "data-slot": "confirm-dialog-description", {desc} }
                }
                div { "data-slot": "confirm-dialog-body", {children} }
                div {
                    "data-slot": "confirm-dialog-actions",
                    button {
                        r#type: "button",
                        disabled: loading,
                        "data-slot": "confirm-dialog-cancel",
                        onclick: move |_| {
                            if !loading && let Some(handler) = on_cancel {
                                handler.call(());
                            }
                        },
                        {cancel_text}
                    }
                    button {
                        r#type: "button",
                        disabled: loading,
                        "data-slot": "confirm-dialog-confirm",
                        "data-tone": tone.as_str(),
                        onclick: move |_| {
                            if !loading && let Some(handler) = on_confirm {
                                handler.call(());
                            }
                        },
                        {confirm_text}
                    }
                }
            }
        }
    }
}
