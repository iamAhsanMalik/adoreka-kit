//! Styled `Button` and `IconButton` components built on semantic `--kit-*` tokens.

use adoreka_headless::{aria_bool, data_flag, merge_attributes};
use dioxus::prelude::*;

fn merge_button_attrs(class: Option<String>, attributes: Vec<Attribute>) -> Vec<Attribute> {
    let mut base = Vec::new();
    if let Some(cls) = class {
        base.push(Attribute::new("class", cls, None, false));
    }
    merge_attributes(vec![base, attributes])
}

/// Visual emphasis variant emitted via `data-variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// High-contrast primary call to action.
    #[default]
    Primary,
    /// Subtle neutral secondary action.
    Secondary,
    /// Bordered neutral button.
    Outline,
    /// Low-emphasis transparent button.
    Ghost,
    /// Destructive action button.
    Danger,
}

impl ButtonVariant {
    /// Returns the canonical lowercase variant token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Danger => "danger",
        }
    }
}

/// Control height scale emitted via `data-size`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    /// Extra-small (`28px` comfortable / `24px` compact).
    Xs,
    /// Small (`34px` comfortable / `28px` compact).
    Sm,
    /// Medium default (`42px` comfortable / `34px` compact).
    #[default]
    Md,
    /// Large (`46px` comfortable / `38px` compact).
    Lg,
}

impl ButtonSize {
    /// Returns the canonical lowercase size token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Accessible styled button defaulting to `type="button"` and forwarding `class` and `attributes`.
#[component]
pub fn Button(
    /// Visual emphasis variant.
    #[props(default)]
    variant: ButtonVariant,
    /// Height and padding scale.
    #[props(default)]
    size: ButtonSize,
    /// Native HTML button type (`"button"`, `"submit"`, `"reset"`).
    #[props(default = "button".to_owned())]
    r#type: String,
    /// Disables interaction when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Marks the button busy via `aria-busy` and disables clicks while loading.
    #[props(default = false)]
    loading: bool,
    /// Optional additional CSS class names merged onto the button.
    #[props(default)]
    class: Option<String>,
    /// Optional click handler.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Optional HTML `name` attribute for form submissions.
    #[props(default)]
    name: Option<String>,
    /// Optional HTML `value` attribute for form submissions.
    #[props(default)]
    value: Option<String>,
    /// Optional HTML `form` owner id.
    #[props(default)]
    form: Option<String>,
    /// Requests autofocus on mount when `true`.
    #[props(default = false)]
    autofocus: bool,
    /// Additional attributes forwarded to the `<button>` element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Button label or icon content.
    children: Element,
) -> Element {
    let is_disabled = disabled || loading;
    let merged_attrs = merge_button_attrs(class, attributes);

    rsx! {
        button {
            r#type,
            name,
            value,
            form,
            autofocus,
            disabled: is_disabled,
            "data-slot": "button",
            "data-variant": variant.as_str(),
            "data-size": size.as_str(),
            "data-loading": data_flag(loading),
            aria_busy: aria_bool(loading),
            onclick: move |evt| {
                if !is_disabled && let Some(handler) = onclick {
                    handler.call(evt);
                }
            },
            ..merged_attrs,
            {children}
        }
    }
}

/// Square icon-only button requiring an explicit `aria_label` (WCAG 4.1.2).
#[component]
pub fn IconButton(
    /// Required accessible name describing the icon action.
    aria_label: String,
    /// Visual emphasis variant.
    #[props(default = ButtonVariant::Ghost)]
    variant: ButtonVariant,
    /// Square control dimension scale.
    #[props(default)]
    size: ButtonSize,
    /// Native HTML button type (`"button"`, `"submit"`, `"reset"`).
    #[props(default = "button".to_owned())]
    r#type: String,
    /// Disables interaction when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Marks the button busy via `aria-busy` and disables clicks while loading.
    #[props(default = false)]
    loading: bool,
    /// Optional additional CSS class names merged onto the button.
    #[props(default)]
    class: Option<String>,
    /// Optional click handler.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Optional HTML `name` attribute for form submissions.
    #[props(default)]
    name: Option<String>,
    /// Optional HTML `value` attribute for form submissions.
    #[props(default)]
    value: Option<String>,
    /// Optional HTML `form` owner id.
    #[props(default)]
    form: Option<String>,
    /// Requests autofocus on mount when `true`.
    #[props(default = false)]
    autofocus: bool,
    /// Additional attributes forwarded to the `<button>` element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Decorative icon content.
    children: Element,
) -> Element {
    let is_disabled = disabled || loading;
    let merged_attrs = merge_button_attrs(class, attributes);

    rsx! {
        button {
            r#type,
            name,
            value,
            form,
            autofocus,
            disabled: is_disabled,
            "aria-label": aria_label,
            "data-slot": "icon-button",
            "data-variant": variant.as_str(),
            "data-size": size.as_str(),
            "data-loading": data_flag(loading),
            aria_busy: aria_bool(loading),
            onclick: move |evt| {
                if !is_disabled && let Some(handler) = onclick {
                    handler.call(evt);
                }
            },
            ..merged_attrs,
            {children}
        }
    }
}
