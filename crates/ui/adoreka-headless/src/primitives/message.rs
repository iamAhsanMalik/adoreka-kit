//! Accessible chat/assistant message article primitives.

use dioxus::prelude::*;

/// Author role emitted as `data-role`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MessageRole {
    /// End-user message.
    #[default]
    User,
    /// Assistant or bot message.
    Assistant,
    /// System announcement.
    System,
}

impl MessageRole {
    /// Returns the `data-role` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::System => "system",
        }
    }
}

/// Delivery lifecycle state emitted as `data-status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MessageStatus {
    /// Outbound transmission in progress.
    Sending,
    /// Accepted by server.
    #[default]
    Sent,
    /// Delivered to recipient.
    Delivered,
    /// Delivery failed.
    Error,
}

impl MessageStatus {
    /// Returns the `data-status` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Sending => "sending",
            Self::Sent => "sent",
            Self::Delivered => "delivered",
            Self::Error => "error",
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Author role.
    #[props(default)]
    pub role_kind: MessageRole,
    /// Delivery status.
    #[props(default)]
    pub status: MessageStatus,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child header, content, and actions slots.
    pub children: Element,
}

/// Top-level semantic message container (`<article>`).
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        article {
            "data-slot": "message",
            "data-role": props.role_kind.as_str(),
            "data-status": props.status.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Author`] and [`Timestamp`] slots.
    pub children: Element,
}

/// Header row containing author and timestamp metadata.
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! { header { "data-slot": "message-header", ..props.attributes, {props.children} } }
}

/// Props for [`Author`].
#[derive(Props, Clone, PartialEq)]
pub struct AuthorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Display name.
    pub children: Element,
}

/// Sender display name slot.
#[component]
pub fn Author(props: AuthorProps) -> Element {
    rsx! { span { "data-slot": "message-author", ..props.attributes, {props.children} } }
}

/// Props for [`Timestamp`].
#[derive(Props, Clone, PartialEq)]
pub struct TimestampProps {
    /// Optional ISO-8601 `datetime` attribute.
    #[props(default)]
    pub datetime: Option<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Formatted timestamp text.
    pub children: Element,
}

/// Semantic `<time>` element displaying when the message was sent.
#[component]
pub fn Timestamp(props: TimestampProps) -> Element {
    rsx! {
        time {
            datetime: props.datetime,
            "data-slot": "message-timestamp",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Message text or rich body.
    pub children: Element,
}

/// Primary message body content.
#[component]
pub fn Content(props: ContentProps) -> Element {
    rsx! { div { "data-slot": "message-content", ..props.attributes, {props.children} } }
}

/// Props for [`Actions`].
#[derive(Props, Clone, PartialEq)]
pub struct ActionsProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Action()`] buttons.
    pub children: Element,
}

/// Message action toolbar (`role="toolbar"`).
#[component]
pub fn Actions(props: ActionsProps) -> Element {
    rsx! {
        div {
            role: "toolbar",
            aria_label: "Message actions",
            "data-slot": "message-actions",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Action()`].
#[derive(Props, Clone, PartialEq)]
pub struct ActionProps {
    /// Callback invoked on activation.
    #[props(default)]
    pub on_click: Callback<MouseEvent>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    pub children: Element,
}

/// Single action button inside [`Actions`].
#[component]
pub fn Action(props: ActionProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            "data-slot": "message-action",
            onclick: move |evt| props.on_click.call(evt),
            ..props.attributes,
            {props.children}
        }
    }
}
