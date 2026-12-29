//! Headless `Badge` primitive with semantic variants, status dot, and remove action.

use dioxus::prelude::*;

use crate::core::attributes::merge_class_attributes;

/// Semantic color variant emitted via `data-variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    /// Muted neutral surface.
    #[default]
    Neutral,
    /// High-contrast accent surface.
    Accent,
    /// Positive success indicator.
    Success,
    /// Warning indicator.
    Warning,
    /// Destructive/error indicator.
    Danger,
    /// Informational indicator.
    Info,
    /// Highlighted AI/automation indicator.
    Ai,
    /// Transparent bordered badge.
    Outline,
}

impl BadgeVariant {
    /// Returns the canonical lowercase variant token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Accent => "accent",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
            Self::Ai => "ai",
            Self::Outline => "outline",
        }
    }
}

/// Compact density scale for [`Badge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeSize {
    /// Small inline badge.
    Sm,
    /// Default medium badge.
    #[default]
    Md,
}

impl BadgeSize {
    /// Returns the canonical lowercase size token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
        }
    }
}

/// Inline status label supporting semantic tones, decorative dot, and removable chip action.
#[component]
pub fn Badge(
    /// Semantic color variant.
    #[props(default)]
    variant: BadgeVariant,
    /// Badge padding/font scale.
    #[props(default)]
    size: BadgeSize,
    /// Renders a decorative leading status dot when `true`.
    #[props(default = false)]
    dot: bool,
    /// Optional callback rendering a native dismiss `<button>` inside the badge.
    #[props(default)]
    on_remove: Option<EventHandler<()>>,
    /// Accessible label for the remove button.
    #[props(default = "Remove badge".to_owned())]
    remove_aria_label: String,
    /// Optional additional CSS classes.
    #[props(default)]
    class: Option<String>,
    /// Additional attributes forwarded to the badge wrapper.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Badge label content.
    children: Element,
) -> Element {
    let merged_attrs = merge_class_attributes(class, attributes);
    rsx! {
        span {
            "data-slot": "badge",
            "data-variant": variant.as_str(),
            "data-size": size.as_str(),
            ..merged_attrs,
            if dot {
                span { "data-slot": "badge-dot", aria_hidden: "true" }
            }
            span { "data-slot": "badge-label", {children} }
            if let Some(handler) = on_remove {
                button {
                    r#type: "button",
                    "aria-label": remove_aria_label,
                    "data-slot": "badge-remove",
                    onclick: move |_| handler.call(()),
                    "×"
                }
            }
        }
    }
}

pub use Badge as Root;
