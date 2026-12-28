//! Headless form-field wrapper binding label, hint, error alert, and character count.

use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_unique_id};

/// Semantic wrapper grouping a form control with its label, hint, validation error, and counter.
#[component]
pub fn FormField(
    /// Id of the associated form control for `<label for="...">`.
    #[props(default)]
    for_id: Option<String>,
    /// Optional visible label text.
    #[props(default)]
    label: Option<String>,
    /// Marks the field as required when `true`.
    #[props(default = false)]
    required: bool,
    /// Marks the field wrapper as disabled when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Optional helper hint rendered beneath the control.
    #[props(default)]
    hint: Option<String>,
    /// Optional validation error message announced via `role="alert"`.
    #[props(default)]
    error: Option<String>,
    /// Optional `(current_len, max_len)` character counter readout.
    #[props(default)]
    character_count: Option<(usize, Option<usize>)>,
    /// Additional attributes forwarded to the wrapper container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Input or control slot rendered inside the field.
    #[props(default)]
    children: Element,
) -> Element {
    let desc_id = use_unique_id();
    let error_id = use_unique_id();
    let invalid = error.is_some();
    let has_hint = !invalid && hint.is_some();
    let did = desc_id.read().clone();
    let eid = error_id.read().clone();
    let described_by = if invalid {
        Some(eid.clone())
    } else if has_hint {
        Some(did.clone())
    } else {
        None
    };

    rsx! {
        div {
            "data-slot": "form-field",
            "data-invalid": data_flag(invalid),
            "data-disabled": data_flag(disabled),
            "data-required": data_flag(required),
            ..attributes,
            if let Some(label_text) = label {
                label {
                    r#for: for_id,
                    "data-slot": "form-field-label",
                    {label_text}
                    if required {
                        span { "data-slot": "form-field-required", aria_hidden: "true", " *" }
                    }
                }
            }
            div {
                "data-slot": "form-field-control",
                aria_invalid: aria_bool(invalid),
                aria_describedby: described_by,
                {children}
            }
            if let Some(err) = error {
                p { id: "{eid}", role: "alert", "data-slot": "form-field-error", {err} }
            } else if let Some(hint_text) = hint {
                p { id: "{did}", "data-slot": "form-field-hint", {hint_text} }
            }
            if let Some((count, max)) = character_count {
                {
                    let display = match max {
                        Some(limit) => format!("{count}/{limit}"),
                        None => count.to_string(),
                    };
                    rsx! {
                        span { "data-slot": "form-field-count", {display} }
                    }
                }
            }
        }
    }
}
