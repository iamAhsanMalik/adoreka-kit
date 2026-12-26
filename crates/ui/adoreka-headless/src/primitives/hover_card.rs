//! Non-modal hover/focus card primitives (`Trigger` + `Popup`).

use dioxus::prelude::*;

use crate::core::{
    ContentAlign, ContentSide, aria_bool, data_flag, use_controlled, use_global_escape_listener,
    use_unique_id,
};

#[derive(Clone, Copy)]
struct HoverCardCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,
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
    /// Disables hover/focus opening.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Top-level hover card container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let popup_id = use_unique_id();
    use_context_provider(|| HoverCardCtx { open, set_open, disabled: props.disabled, popup_id });

    let is_open = open();
    let is_disabled = (props.disabled)();
    rsx! {
        span {
            "data-slot": "hover-card",
            "data-state": if is_open { "open" } else { "closed" },
            "data-disabled": data_flag(is_disabled),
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
    /// Interactive trigger content.
    pub children: Element,
}

/// Trigger revealing [`Popup`] on hover or keyboard focus.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<HoverCardCtx>();
    let is_open = (ctx.open)();
    let pid = ctx.popup_id.read().clone();

    rsx! {
        button {
            r#type: "button",
            aria_expanded: aria_bool(is_open),
            aria_controls: if is_open { Some(pid) },
            "data-slot": "hover-card-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onmouseenter: move |_| {
                if !(ctx.disabled)() {
                    ctx.set_open.call(true);
                }
            },
            onmouseleave: move |_| ctx.set_open.call(false),
            onfocus: move |_| {
                if !(ctx.disabled)() {
                    ctx.set_open.call(true);
                }
            },
            onblur: move |_| ctx.set_open.call(false),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Placement side relative to trigger.
    #[props(default = ContentSide::Bottom)]
    pub side: ContentSide,
    /// Placement alignment relative to trigger.
    #[props(default = ContentAlign::Center)]
    pub align: ContentAlign,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Popup content.
    pub children: Element,
}

/// Floating content panel dismissible via Escape key.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<HoverCardCtx>();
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
            role: "region",
            "data-slot": "hover-card-popup",
            "data-state": "open",
            "data-side": props.side.as_str(),
            "data-align": props.align.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}
