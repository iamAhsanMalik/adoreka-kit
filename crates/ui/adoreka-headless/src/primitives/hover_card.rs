//! Non-modal hover/focus card primitives (`Trigger` + `Popup`) with hoverable popup,
//! LIFO Escape dismissal, and viewport-aware floating placement.

use dioxus::prelude::*;
use dioxus_vdom::{AttributeValue, use_drop};

fn use_sync_explicit_id(mut id_sig: Signal<String>, attrs: &[Attribute]) {
    let custom_id = attrs.iter().rev().find_map(|a| {
        if a.name == "id"
            && a.namespace.is_none()
            && let AttributeValue::Text(s) = &a.value
            && !s.is_empty()
        {
            Some(s.clone())
        } else {
            None
        }
    });
    let orig_id = use_hook(|| id_sig.peek().clone());
    let orig_drop = orig_id.clone();
    use_effect(use_reactive!(|(custom_id,)| {
        let target = custom_id.as_deref().unwrap_or(orig_id.as_str());
        if id_sig.peek().as_str() != target {
            id_sig.set(target.to_owned());
        }
    }));
    use_drop(move || {
        if id_sig.try_peek().is_ok_and(|cur| cur.as_str() != orig_drop.as_str())
            && let Ok(mut id) = id_sig.try_write()
        {
            id.clone_from(&orig_drop);
        }
    });
}

use crate::core::{
    ContentAlign, ContentSide, FloatingOptions, aria_bool, data_flag, merge_attributes,
    use_controlled, use_escape_layer, use_floating, use_unique_id,
};

#[derive(Clone, Copy)]
struct HoverCardCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,
    trigger_id: Signal<String>,
    popup_id: Signal<String>,
    trigger_hovered: Signal<bool>,
    popup_hovered: Signal<bool>,
    focused: Signal<bool>,
}

impl HoverCardCtx {
    fn sync_open(self) {
        let should_open = !(self.disabled)()
            && (*self.trigger_hovered.peek() || *self.popup_hovered.peek() || *self.focused.peek());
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
    let trigger_id = use_unique_id();
    let popup_id = use_unique_id();
    let trigger_hovered = use_signal(|| false);
    let popup_hovered = use_signal(|| false);
    let focused = use_signal(|| false);
    use_context_provider(|| HoverCardCtx {
        open,
        set_open,
        disabled: props.disabled,
        trigger_id,
        popup_id,
        trigger_hovered,
        popup_hovered,
        focused,
    });

    let is_open = open();
    let is_disabled = (props.disabled)();
    rsx! {
        span {
            "data-slot": "hover-card",
            "data-state": if is_open { "open" } else { "closed" },
            "data-disabled": aria_bool(is_disabled),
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
    let mut ctx = use_context::<HoverCardCtx>();
    let is_open = (ctx.open)();
    let tid = ctx.trigger_id.read().clone();
    let pid = ctx.popup_id.read().clone();

    rsx! {
        button {
            id: "{tid}",
            r#type: "button",
            aria_expanded: aria_bool(is_open),
            aria_controls: is_open.then_some(pid.clone()),
            aria_describedby: is_open.then_some(pid),
            "data-slot": "hover-card-trigger",
            "data-state": if is_open { "open" } else { "closed" },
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
    /// Placement side relative to trigger.
    #[props(default = ContentSide::Bottom)]
    pub side: ContentSide,
    /// Placement alignment relative to trigger.
    #[props(default = ContentAlign::Center)]
    pub align: ContentAlign,
    /// Offset gap between trigger and card in pixels.
    #[props(default = 6.0)]
    pub side_offset: f64,
    /// Automatically flip/shift within the viewport using `use_floating` on `wasm32`.
    #[props(default = true)]
    pub auto_position: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Popup content.
    pub children: Element,
}

/// Floating content panel dismissible via LIFO Escape stack and safe to hover over.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let mut ctx = use_context::<HoverCardCtx>();
    use_sync_explicit_id(ctx.popup_id, &props.attributes);
    let auto_pos_prop = props.auto_position;
    let mut auto_pos = use_signal(|| auto_pos_prop);
    use_effect(use_reactive!(|(auto_pos_prop,)| {
        if *auto_pos.peek() != auto_pos_prop {
            auto_pos.set(auto_pos_prop);
        }
    }));
    let float_open = use_memo(move || *auto_pos.read() && (ctx.open)());
    let floating = use_floating(
        float_open,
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
    let mut base_attrs = vec![Attribute::new("id", pid, None, false)];
    if let Some(st) = style_attr {
        base_attrs.push(Attribute::new("style", st, None, false));
    }
    let merged = merge_attributes(vec![base_attrs, props.attributes]);
    rsx! {
        div {
            role: "region",
            "data-slot": "hover-card-popup",
            "data-state": "open",
            "data-open": data_flag(true),
            "data-side": side_attr,
            "data-align": align_attr,
            onpointerenter: move |_| {
                ctx.popup_hovered.set(true);
                ctx.sync_open();
            },
            onpointerleave: move |_| {
                ctx.popup_hovered.set(false);
                ctx.sync_open();
            },
            ..merged,
            {props.children}
        }
    }
}
