//! Accessible alert banner primitives (`role="alert"` / `role="status"`).

use dioxus::prelude::*;

/// Semantic severity variant emitted as `data-variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlertVariant {
    /// Neutral informational banner (`role="status"`).
    #[default]
    Default,
    /// Error or destructive action banner (`role="alert"`).
    Destructive,
    /// Warning banner (`role="alert"`).
    Warning,
    /// Success confirmation banner (`role="status"`).
    Success,
    /// Informational callout banner (`role="status"`).
    Info,
}

impl AlertVariant {
    /// Returns the `data-variant` attribute string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
            Self::Warning => "warning",
            Self::Success => "success",
            Self::Info => "info",
        }
    }

    /// Returns `"alert"` for urgent severities and `"status"` for non-urgent variants.
    pub const fn aria_role(self) -> &'static str {
        match self {
            Self::Destructive | Self::Warning => "alert",
            Self::Default | Self::Success | Self::Info => "status",
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Visual/semantic alert severity.
    #[props(default)]
    pub variant: AlertVariant,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Title`] and [`Description`] elements.
    pub children: Element,
}

/// Top-level alert banner container.
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        div {
            role: props.variant.aria_role(),
            "data-slot": "alert",
            "data-variant": props.variant.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Title text.
    pub children: Element,
}

/// Alert heading text.
#[component]
pub fn Title(props: TitleProps) -> Element {
    rsx! {
        div {
            "data-slot": "alert-title",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting description text.
    pub children: Element,
}

/// Alert body description text.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    rsx! {
        div {
            "data-slot": "alert-description",
            ..props.attributes,
            {props.children}
        }
    }
}
