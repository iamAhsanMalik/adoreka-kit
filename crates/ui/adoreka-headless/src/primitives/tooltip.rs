//! Accessible tooltip primitives (`role="tooltip"`, `aria-describedby`, Escape dismissal).

use dioxus::prelude::*;

use crate::core::{
    ContentAlign, ContentSide, use_controlled, use_global_escape_listener, use_unique_id,
};

#[derive(Clone, Copy)]
struct TooltipCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    popup_id: Signal<String>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled open state.
    pub open: ReadSignal<Option<bool>>,
    /// Default open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Top-level tooltip container coordinating hover/focus visibility and ARIA wiring.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let popup_id = use_unique_id();

    use_context_provider(|| TooltipCtx { open, set_open, popup_id });

    let is_open = open();
    rsx! {
        span {
            "data-slot": "tooltip",
            "data-state": if is_open { "open" } else { "closed" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label or icon content.
    pub children: Element,
}

/// Focusable trigger button displaying the tooltip on pointer enter or keyboard focus.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<TooltipCtx>();
    let is_open = (ctx.open)();
    let pid = ctx.popup_id.read().clone();

    rsx! {
        button {
            r#type: "button",
            aria_describedby: if is_open { Some(pid) },
            "data-slot": "tooltip-trigger",
            onpointerenter: move |_| ctx.set_open.call(true),
            onpointerleave: move |_| ctx.set_open.call(false),
            onfocus: move |_| ctx.set_open.call(true),
            onblur: move |_| ctx.set_open.call(false),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Preferred side relative to the trigger.
    #[props(default)]
    pub side: ContentSide,
    /// Alignment along the trigger axis.
    #[props(default)]
    pub align: ContentAlign,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tooltip copy.
    pub children: Element,
}

/// Floating tooltip bubble (`role="tooltip"`) dismissible via Escape.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<TooltipCtx>();
    use_global_escape_listener(move || {
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
    });

    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();

    rsx! {
        div {
            id: "{pid}",
            role: "tooltip",
            "data-slot": "tooltip-popup",
            "data-state": "open",
            "data-side": props.side.as_str(),
            "data-align": props.align.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching Radix/shadcn naming (`Tooltip::Content`).
pub use Popup as Content;
