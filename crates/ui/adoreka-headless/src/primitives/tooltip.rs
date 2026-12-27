//! Accessible tooltip primitives (`role="tooltip"`, `aria-describedby`, Escape dismissal).

use dioxus::prelude::*;

use crate::core::{
    ContentAlign, ContentSide, FloatingOptions, use_controlled, use_escape_layer, use_floating,
    use_unique_id,
};

#[derive(Clone, Copy)]
struct TooltipCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    trigger_id: Signal<String>,
    popup_id: Signal<String>,
    trigger_hovered: Signal<bool>,
    popup_hovered: Signal<bool>,
    focused: Signal<bool>,
}

impl TooltipCtx {
    fn sync_open(self) {
        let should_open =
            *self.trigger_hovered.peek() || *self.popup_hovered.peek() || *self.focused.peek();
        if should_open != (self.open)() {
            self.set_open.call(should_open);
        }
    }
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
    let trigger_id = use_unique_id();
    let popup_id = use_unique_id();
    let trigger_hovered = use_signal(|| false);
    let popup_hovered = use_signal(|| false);
    let focused = use_signal(|| false);

    use_context_provider(|| TooltipCtx {
        open,
        set_open,
        trigger_id,
        popup_id,
        trigger_hovered,
        popup_hovered,
        focused,
    });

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
    let mut ctx = use_context::<TooltipCtx>();
    let is_open = (ctx.open)();
    let tid = ctx.trigger_id.read().clone();
    let pid = ctx.popup_id.read().clone();

    rsx! {
        button {
            id: "{tid}",
            r#type: "button",
            aria_describedby: if is_open { Some(pid) },
            "data-slot": "tooltip-trigger",
            onpointerenter: move |_| {
                ctx.trigger_hovered.set(true);
                ctx.sync_open();
            },
            onpointerleave: move |_| {
                ctx.trigger_hovered.set(false);
                ctx.sync_open();
            },
            onfocus: move |_| {
                ctx.focused.set(true);
                ctx.sync_open();
            },
            onblur: move |_| {
                ctx.focused.set(false);
                ctx.sync_open();
            },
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
    /// Offset gap between trigger and tooltip in pixels.
    #[props(default = 6.0)]
    pub side_offset: f64,
    /// Automatically flip/shift within the viewport using `use_floating` on `wasm32`.
    #[props(default = true)]
    pub auto_position: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tooltip copy.
    pub children: Element,
}

/// Floating tooltip bubble (`role="tooltip"`) dismissible via Escape.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let mut ctx = use_context::<TooltipCtx>();
    let floating = use_floating(
        ctx.open,
        ctx.trigger_id,
        ctx.popup_id,
        FloatingOptions {
            side: props.side,
            align: props.align,
            side_offset: props.side_offset,
            ..FloatingOptions::default()
        },
    );
    use_escape_layer(ctx.open, move || {
        ctx.trigger_hovered.set(false);
        ctx.popup_hovered.set(false);
        ctx.focused.set(false);
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
    });

    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    let placement = if props.auto_position { floating.read().clone() } else { None };
    let (side_attr, align_attr, style_attr) = match placement {
        Some(pos) => (pos.side.as_str(), pos.align.as_str(), Some(pos.style)),
        None => (props.side.as_str(), props.align.as_str(), None),
    };

    rsx! {
        div {
            id: "{pid}",
            role: "tooltip",
            "data-slot": "tooltip-popup",
            "data-state": "open",
            "data-side": side_attr,
            "data-align": align_attr,
            style: style_attr,
            onpointerenter: move |_| {
                ctx.popup_hovered.set(true);
                ctx.sync_open();
            },
            onpointerleave: move |_| {
                ctx.popup_hovered.set(false);
                ctx.sync_open();
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching Radix/shadcn naming (`Tooltip::Content`).
pub use Popup as Content;
