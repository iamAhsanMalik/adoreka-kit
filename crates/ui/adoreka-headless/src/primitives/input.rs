//! Headless `Input` and `Textarea` form controls with ARIA state attributes.

use dioxus::prelude::*;

use crate::core::attributes::merge_class_attributes;
use crate::core::{aria_bool, data_flag};

/// Density scale emitted via `data-size` on [`Input`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputSize {
    /// Small density scale.
    Sm,
    /// Default medium density scale.
    #[default]
    Md,
    /// Large density scale.
    Lg,
}

impl InputSize {
    /// Returns the canonical lowercase size token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Single-line text input forwarding standard HTML and ARIA attributes.
#[component]
pub fn Input(
    /// Optional HTML input id.
    #[props(default)]
    id: Option<String>,
    /// HTML input type (`"text"`, `"email"`, `"search"`, etc.).
    #[props(default = "text".to_owned())]
    r#type: String,
    /// Controlled input value.
    #[props(default)]
    value: Option<String>,
    /// Placeholder text.
    #[props(default)]
    placeholder: Option<String>,
    /// Height scale token.
    #[props(default)]
    size: InputSize,
    /// Disables editing when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Marks the control invalid via `aria-invalid` and `data-invalid`.
    #[props(default = false)]
    invalid: bool,
    /// Marks the control required via `aria-required`.
    #[props(default = false)]
    required: bool,
    /// Optional additional CSS class names.
    #[props(default)]
    class: Option<String>,
    /// Input change handler receiving the updated value string.
    #[props(default)]
    oninput: Option<EventHandler<String>>,
    /// Optional HTML `name` attribute.
    #[props(default)]
    name: Option<String>,
    /// Optional HTML `autocomplete` attribute.
    #[props(default)]
    autocomplete: Option<String>,
    /// Marks the input read-only when `true`.
    #[props(default = false)]
    readonly: bool,
    /// Optional HTML `maxlength` attribute.
    #[props(default)]
    maxlength: Option<i64>,
    /// Requests autofocus on mount when `true`.
    #[props(default = false)]
    autofocus: bool,
    /// Additional attributes forwarded to the `<input>` element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let merged_attrs = merge_class_attributes(class, attributes);
    rsx! {
        input {
            id,
            name,
            autocomplete,
            readonly,
            maxlength,
            autofocus,
            r#type,
            value,
            placeholder,
            disabled,
            required,
            aria_invalid: aria_bool(invalid),
            aria_required: aria_bool(required),
            "data-slot": "input",
            "data-size": size.as_str(),
            "data-invalid": data_flag(invalid),
            oninput: move |evt| {
                if let Some(handler) = oninput {
                    handler.call(evt.value());
                }
            },
            ..merged_attrs,
        }
    }
}

pub use Input as Root;

/// Multi-line text area forwarding standard HTML and ARIA attributes.
#[component]
pub fn Textarea(
    /// Optional HTML textarea id.
    #[props(default)]
    id: Option<String>,
    /// Controlled text value.
    #[props(default)]
    value: Option<String>,
    /// Placeholder text.
    #[props(default)]
    placeholder: Option<String>,
    /// Disables editing when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Marks the control invalid via `aria-invalid` and `data-invalid`.
    #[props(default = false)]
    invalid: bool,
    /// Marks the control required via `aria-required`.
    #[props(default = false)]
    required: bool,
    /// Optional additional CSS class names.
    #[props(default)]
    class: Option<String>,
    /// Input change handler receiving the updated text value.
    #[props(default)]
    oninput: Option<EventHandler<String>>,
    /// Optional HTML `name` attribute.
    #[props(default)]
    name: Option<String>,
    /// Optional HTML `rows` attribute.
    #[props(default)]
    rows: Option<i64>,
    /// Optional HTML `cols` attribute.
    #[props(default)]
    cols: Option<i64>,
    /// Marks the textarea read-only when `true`.
    #[props(default = false)]
    readonly: bool,
    /// Optional HTML `maxlength` attribute.
    #[props(default)]
    maxlength: Option<i64>,
    /// Requests autofocus on mount when `true`.
    #[props(default = false)]
    autofocus: bool,
    /// Additional attributes forwarded to the `<textarea>` element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let merged_attrs = merge_class_attributes(class, attributes);
    rsx! {
        textarea {
            id,
            name,
            rows,
            cols,
            readonly,
            maxlength,
            autofocus,
            value,
            placeholder,
            disabled,
            required,
            aria_invalid: aria_bool(invalid),
            aria_required: aria_bool(required),
            "data-slot": "textarea",
            "data-invalid": data_flag(invalid),
            oninput: move |evt| {
                if let Some(handler) = oninput {
                    handler.call(evt.value());
                }
            },
            ..merged_attrs,
        }
    }
}
