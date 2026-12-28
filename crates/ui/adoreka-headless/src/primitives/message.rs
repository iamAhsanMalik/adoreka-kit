//! Accessible chat/assistant message article primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{RovingState, use_roving_state};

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

#[derive(Clone, Copy)]
struct MessageActionsCtx {
    roving: RovingState,
    next_index: CopyValue<usize>,
}

/// Message action toolbar (`role="toolbar"`) with horizontal roving tabindex.
#[component]
pub fn Actions(props: ActionsProps) -> Element {
    let roving = use_roving_state(0).with_tabbable_when_empty(true);
    let next_index = use_hook(|| CopyValue::new(0usize));
    use_context_provider(|| MessageActionsCtx { roving, next_index });
    rsx! {
        div {
            role: "toolbar",
            aria_label: "Message actions",
            aria_orientation: "horizontal",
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
    if try_use_context::<MessageActionsCtx>().is_some() {
        return rsx! {
            ToolbarAction {
                on_click: props.on_click,
                attributes: props.attributes,
                {props.children}
            }
        };
    }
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

#[component]
fn ToolbarAction(
    on_click: Callback<MouseEvent>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<MessageActionsCtx>();
    let index = use_hook(|| {
        let mut next = ctx.next_index;
        let idx = next.try_peek().ok().map_or(0, |g| *g);
        if let Ok(mut g) = next.try_write() {
            *g = idx.saturating_add(1);
        }
        idx
    });
    let action_id = ctx.roving.item_id(index);
    ctx.roving.register(index, action_id.clone(), false);
    let tab_index = if ctx.roving.is_tab_stop(index) { "0" } else { "-1" };
    rsx! {
        button {
            id: "{action_id}",
            r#type: "button",
            tabindex: "{tab_index}",
            "data-slot": "message-action",
            onmounted: move |evt| ctx.roving.register_mounted(index, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(index),
            onclick: move |evt| {
                ctx.roving.set_focused(index);
                on_click.call(evt);
            },
            onkeydown: move |evt: KeyboardEvent| handle_toolbar_key(&evt, index, ctx.roving),
            ..attributes,
            {children}
        }
    }
}

fn handle_toolbar_key(evt: &KeyboardEvent, index: usize, roving: RovingState) {
    match evt.key() {
        Key::Named(NamedKey::ArrowRight) => {
            evt.prevent_default();
            roving.focus_move(index, 1, true);
        }
        Key::Named(NamedKey::ArrowLeft) => {
            evt.prevent_default();
            roving.focus_move(index, -1, true);
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            roving.focus_first();
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            roving.focus_last();
        }
        _ => {}
    }
}
