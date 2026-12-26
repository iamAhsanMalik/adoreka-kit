//! Accessible chat message scroller primitives (`role="log"`, jump-to-bottom control).

use dioxus::prelude::*;

/// Returns `true` when scroll position is within `threshold` pixels of the bottom edge.
pub fn is_at_bottom(
    scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
    threshold: f64,
) -> bool {
    let remaining = scroll_height - (scroll_top + client_height);
    remaining <= threshold.max(0.0)
}

#[derive(Clone, Copy)]
struct ScrollerCtx {
    at_bottom: Signal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Initial stick-to-bottom state.
    #[props(default = true)]
    pub default_at_bottom: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Viewport`] and [`JumpToBottom`] elements.
    pub children: Element,
}

/// Top-level message scroller container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let at_bottom = use_signal(|| props.default_at_bottom);
    use_context_provider(|| ScrollerCtx { at_bottom });
    rsx! {
        div {
            "data-slot": "message-scroller",
            "data-at-bottom": if *at_bottom.read() { "true" } else { "false" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Viewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ViewportProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`List`] element.
    pub children: Element,
}

/// Scrollable viewport container.
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    rsx! {
        div {
            "data-slot": "message-scroller-viewport",
            style: "overflow-y: auto;",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Accessible log region label.
    #[props(default = "Conversation messages".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Message entries.
    pub children: Element,
}

/// Live-updating message log (`role="log"`, `aria-live="polite"`).
#[component]
pub fn List(props: ListProps) -> Element {
    rsx! {
        div {
            role: "log",
            aria_label: "{props.aria_label}",
            aria_live: "polite",
            aria_relevant: "additions",
            "data-slot": "message-scroller-list",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`JumpToBottom`].
#[derive(Props, Clone, PartialEq)]
pub struct JumpToBottomProps {
    /// Accessible button label.
    #[props(default = "Jump to latest messages".to_string())]
    pub aria_label: String,
    /// Callback invoked when clicked.
    #[props(default)]
    pub on_jump: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Button jumping back to the bottom of the message log.
#[component]
pub fn JumpToBottom(props: JumpToBottomProps) -> Element {
    let mut ctx = use_context::<ScrollerCtx>();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-slot": "message-scroller-jump",
            onclick: move |_| {
                ctx.at_bottom.set(true);
                props.on_jump.call(());
            },
            ..props.attributes,
            {props.children}
        }
    }
}
