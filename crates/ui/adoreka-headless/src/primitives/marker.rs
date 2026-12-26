//! Semantic marker/tag/status indicator primitives.

use dioxus::prelude::*;

/// Semantic severity variant emitted as `data-variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MarkerVariant {
    /// Neutral marker.
    #[default]
    Default,
    /// Informational marker.
    Info,
    /// Success marker.
    Success,
    /// Warning marker.
    Warning,
    /// Error or destructive marker.
    Destructive,
}

impl MarkerVariant {
    /// Returns the `data-variant` attribute token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Destructive => "destructive",
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Semantic emphasis variant.
    #[props(default)]
    pub variant: MarkerVariant,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Icon`], [`Label`], and [`Badge`] slots.
    pub children: Element,
}

/// Top-level marker wrapper.
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        span {
            "data-slot": "marker",
            "data-variant": props.variant.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Icon`].
#[derive(Props, Clone, PartialEq)]
pub struct IconProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Icon content.
    pub children: Element,
}

/// Decorative icon slot inside [`Root`] (`aria-hidden="true"`).
#[component]
pub fn Icon(props: IconProps) -> Element {
    rsx! { span { aria_hidden: "true", "data-slot": "marker-icon", ..props.attributes, {props.children} } }
}

/// Props for [`Label`].
#[derive(Props, Clone, PartialEq)]
pub struct LabelProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Label text.
    pub children: Element,
}

/// Primary marker label slot.
#[component]
pub fn Label(props: LabelProps) -> Element {
    rsx! { span { "data-slot": "marker-label", ..props.attributes, {props.children} } }
}

/// Props for [`Badge`].
#[derive(Props, Clone, PartialEq)]
pub struct BadgeProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Counter or short badge value.
    pub children: Element,
}

/// Compact badge slot inside [`Root`].
#[component]
pub fn Badge(props: BadgeProps) -> Element {
    rsx! { span { "data-slot": "marker-badge", ..props.attributes, {props.children} } }
}
