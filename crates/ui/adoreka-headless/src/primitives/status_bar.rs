//! Accessible application status bar primitives (`role="status"`).

use dioxus::prelude::*;

/// Horizontal alignment token for a status bar [`Section`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusSectionAlign {
    /// Leading edge.
    #[default]
    Start,
    /// Center group.
    Center,
    /// Trailing edge.
    End,
}

impl StatusSectionAlign {
    /// Returns the `data-align` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Accessible label for the status bar.
    #[props(default = "Status bar".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Section`] elements.
    pub children: Element,
}

/// Top-level bottom status bar container (`role="status"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        footer {
            role: "status",
            aria_label: "{props.aria_label}",
            "data-slot": "status-bar",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Section`].
#[derive(Props, Clone, PartialEq)]
pub struct SectionProps {
    /// Alignment slot within the status bar.
    #[props(default)]
    pub align: StatusSectionAlign,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] and [`Separator`] elements.
    pub children: Element,
}

/// Alignment section inside [`Root`].
#[component]
pub fn Section(props: SectionProps) -> Element {
    rsx! {
        div {
            "data-slot": "status-bar-section",
            "data-align": props.align.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label or readout.
    pub children: Element,
}

/// Individual readout item inside a status bar [`Section`].
#[component]
pub fn Item(props: ItemProps) -> Element {
    rsx! { span { "data-slot": "status-bar-item", ..props.attributes, {props.children} } }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Decorative vertical divider between status bar items.
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    rsx! {
        span {
            role: "separator",
            aria_orientation: "vertical",
            aria_hidden: "true",
            "data-slot": "status-bar-separator",
            ..props.attributes,
        }
    }
}
