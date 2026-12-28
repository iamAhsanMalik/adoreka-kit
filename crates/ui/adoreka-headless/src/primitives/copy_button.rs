//! Headless copy-to-clipboard button primitive.

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::{copy_text_to_clipboard, data_flag, dom};

/// Copies `text` to the system clipboard using the typed `wasm32` `web-sys` Clipboard API.
///
/// Returns `true` if the browser clipboard API was invoked, or `false` on non-WASM targets
/// or when no browser `Window` is available.
#[must_use]
pub fn copy_to_clipboard(text: &str) -> bool {
    copy_text_to_clipboard(text)
}

/// Accessible button that copies text to the clipboard and exposes a polite copied state.
#[component]
pub fn CopyButton(
    /// Text written to the clipboard when activated.
    text: String,
    /// Idle button label. Defaults to `"Copy"`.
    #[props(default)]
    label: Option<String>,
    /// Label announced after copying. Defaults to `"Copied"`.
    #[props(default)]
    copied_label: Option<String>,
    /// Invoked with the copied text when the button is clicked.
    #[props(default)]
    on_copied: Option<EventHandler<String>>,
    /// Disables the button when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Accessible label overriding the visible text when provided.
    #[props(default)]
    aria_label: Option<String>,
    /// Additional attributes forwarded to the `<button>` element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut copied = use_signal(|| false);
    let mut reset_timer = use_hook(|| CopyValue::new(None::<dom::TimeoutGuard>));
    use_drop(move || {
        if let Ok(mut slot) = reset_timer.try_write() {
            *slot = None;
        }
    });

    let current_label = if copied() {
        copied_label.unwrap_or_else(|| "Copied".to_owned())
    } else {
        label.unwrap_or_else(|| "Copy".to_owned())
    };
    let accessible_label = aria_label.unwrap_or_else(|| current_label.clone());

    rsx! {
        button {
            r#type: "button",
            disabled,
            "data-slot": "copy-button",
            "data-copied": data_flag(copied()),
            "aria-label": accessible_label,
            aria_live: "polite",
            onclick: move |_| {
                if disabled || !copy_to_clipboard(&text) {
                    return;
                }
                copied.set(true);
                if let Ok(mut slot) = reset_timer.try_write() {
                    *slot = dom::schedule_timeout(2000, move || {
                        if let Ok(mut flag) = copied.try_write() {
                            *flag = false;
                        }
                    });
                }
                if let Some(handler) = on_copied {
                    handler.call(text.clone());
                }
            },
            ..attributes,
            {current_label}
        }
    }
}
