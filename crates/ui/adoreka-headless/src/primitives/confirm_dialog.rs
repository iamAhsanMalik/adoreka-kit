//! Headless confirmation alert-dialog primitive.

use dioxus::prelude::*;

use crate::core::attributes::{extract_id_attr, use_sync_explicit_id};
use crate::core::{
    aria_bool, merge_attributes, use_escape_layer, use_focus_trap, use_outside_scroll_lock,
    use_unique_id,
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
    use_sync_explicit_id(dialog_id, &attributes);
    let mut open_sig = use_signal(|| open);
    let mut loading_sig = use_signal(|| loading);
    let mut on_cancel_sig = use_signal(|| on_cancel);
    use_effect(use_reactive!(|(open, loading, on_cancel)| {
        if *open_sig.peek() != open {
            open_sig.set(open);
        }
        if *loading_sig.peek() != loading {
            loading_sig.set(loading);
        }
        if *on_cancel_sig.peek() != on_cancel {
            on_cancel_sig.set(on_cancel);
        }
    }));
    use_escape_layer(open_sig, move || {
        if open_sig()
            && !loading_sig()
            && let Some(handler) = *on_cancel_sig.peek()
        {
            handler.call(());
        }
    });
    use_focus_trap(dialog_id, open_sig);
    use_outside_scroll_lock(dialog_id, open_sig);

    if !open {
        return rsx! {};
    }
    let did = extract_id_attr(&attributes).unwrap_or_else(|| dialog_id.read().clone());

    let has_desc = description.is_some();
    let confirm_text = confirm_label.unwrap_or_else(|| "Confirm".to_owned());
    let cancel_text = cancel_label.unwrap_or_else(|| "Cancel".to_owned());
    let mut base_attrs = vec![
        Attribute::new("id", did, None, false),
        Attribute::new("role", "alertdialog", None, false),
        Attribute::new("tabindex", "-1", None, false),
        Attribute::new("aria-modal", aria_bool(true), None, false),
        Attribute::new("aria-labelledby", title_id.clone(), None, false),
        Attribute::new("aria-busy", aria_bool(loading), None, false),
        Attribute::new("data-tone", tone.as_str(), None, false),
    ];
    if has_desc {
        base_attrs.push(Attribute::new("aria-describedby", desc_id.clone(), None, false));
    }
    if loading {
        base_attrs.push(Attribute::new("data-loading", "", None, false));
    }
    let merged_attrs = merge_attributes(vec![base_attrs, attributes]);

    rsx! {
        div {
            "data-slot": "confirm-dialog-portal",
            div {
                role: "presentation",
                "data-slot": "confirm-dialog-backdrop",
                "data-tone": tone.as_str(),
            }
            div {
                "data-slot": "confirm-dialog",
                onkeydown: move |evt: KeyboardEvent| {
                    handle_confirm_escape_fallback(&evt, loading_sig, on_cancel_sig);
                },
                ..merged_attrs,
                h2 { id: title_id, "data-slot": "confirm-dialog-title", {title} }
                if let Some(desc) = description {
                    p { id: desc_id.clone(), "data-slot": "confirm-dialog-description", {desc} }
                }
                div { "data-slot": "confirm-dialog-body", {children} }
                {render_confirm_actions(tone, loading, cancel_text, confirm_text, on_cancel, on_confirm)}
            }
        }
    }
}

fn handle_confirm_escape_fallback(
    evt: &KeyboardEvent,
    loading_sig: Signal<bool>,
    on_cancel_sig: Signal<Option<EventHandler<()>>>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    if matches!(evt.key(), Key::Named(NamedKey::Escape)) && !loading_sig() {
        evt.stop_propagation();
        if let Some(handler) = *on_cancel_sig.peek() {
            handler.call(());
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (evt, loading_sig, on_cancel_sig);
}

fn render_confirm_actions(
    tone: ConfirmTone,
    loading: bool,
    cancel_text: String,
    confirm_text: String,
    on_cancel: Option<EventHandler<()>>,
    on_confirm: Option<EventHandler<()>>,
) -> Element {
    rsx! {
        div { "data-slot": "confirm-dialog-actions",
            button {
                r#type: "button", disabled: loading, "data-slot": "confirm-dialog-cancel",
                onclick: move |_| { if !loading && let Some(h) = on_cancel { h.call(()); } },
                {cancel_text}
            }
            button {
                r#type: "button", disabled: loading, "data-slot": "confirm-dialog-confirm",
                "data-tone": tone.as_str(),
                onclick: move |_| { if !loading && let Some(h) = on_confirm { h.call(()); } },
                {confirm_text}
            }
        }
    }
}
