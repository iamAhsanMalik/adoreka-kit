//! Accessible chat message bubble primitives.

use dioxus::prelude::*;

/// Horizontal alignment of a chat bubble emitted as `data-placement`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BubblePlacement {
    /// Incoming message aligned at the inline start.
    #[default]
    Start,
    /// Outgoing message aligned at the inline end.
    End,
}

impl BubblePlacement {
    /// Returns the `data-placement` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Visual emphasis variant emitted as `data-variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BubbleVariant {
    /// Subtle neutral surface.
    #[default]
    Default,
    /// Solid tinted surface.
    Filled,
    /// Bordered transparent surface.
    Outline,
}

impl BubbleVariant {
    /// Returns the `data-variant` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Filled => "filled",
            Self::Outline => "outline",
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Inline start/end placement.
    #[props(default)]
    pub placement: BubblePlacement,
    /// Surface variant token.
    #[props(default)]
    pub variant: BubbleVariant,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child bubble slots.
    pub children: Element,
}

/// Top-level chat bubble container.
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        div {
            "data-slot": "bubble",
            "data-placement": props.placement.as_str(),
            "data-variant": props.variant.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Avatar`].
#[derive(Props, Clone, PartialEq)]
pub struct AvatarProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Avatar content.
    pub children: Element,
}

/// Optional sender avatar slot.
#[component]
pub fn Avatar(props: AvatarProps) -> Element {
    rsx! { div { "data-slot": "bubble-avatar", ..props.attributes, {props.children} } }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Sender name or timestamp content.
    pub children: Element,
}

/// Bubble header slot.
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! { div { "data-slot": "bubble-header", ..props.attributes, {props.children} } }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Bubble body content.
    pub children: Element,
}

/// Primary bubble message body.
#[component]
pub fn Content(props: ContentProps) -> Element {
    rsx! { div { "data-slot": "bubble-content", ..props.attributes, {props.children} } }
}

/// Props for [`Footer`].
#[derive(Props, Clone, PartialEq)]
pub struct FooterProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Metadata or actions slot.
    pub children: Element,
}

/// Bubble footer metadata slot.
#[component]
pub fn Footer(props: FooterProps) -> Element {
    rsx! { div { "data-slot": "bubble-footer", ..props.attributes, {props.children} } }
}

/// Props for [`Typing`].
#[derive(Props, Clone, PartialEq)]
pub struct TypingProps {
    /// Accessible screen-reader announcement.
    #[props(default = "Typing".to_string())]
    pub label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Visual indicator dots.
    #[props(default)]
    pub children: Element,
}

/// Live typing indicator (`role="status"`).
#[component]
pub fn Typing(props: TypingProps) -> Element {
    rsx! {
        div {
            role: "status",
            aria_label: "{props.label}",
            "data-slot": "bubble-typing",
            ..props.attributes,
            {props.children}
        }
    }
}
