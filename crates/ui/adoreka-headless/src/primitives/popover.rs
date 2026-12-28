//! Accessible popover primitives with placement attributes, Escape, and outside dismissal.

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
    use_controlled, use_escape_layer, use_floating, use_outside_dismiss_when, use_unique_id,
};

#[derive(Clone, Copy)]
struct PopoverCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    root_id: Signal<String>,
    trigger_id: Signal<String>,
    popup_id: Signal<String>,
    title_id: Signal<String>,
    desc_id: Signal<String>,
    has_title: Signal<bool>,
    has_desc: Signal<bool>,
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

/// Top-level popover container coordinating trigger and floating content.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let root_id = use_unique_id();
    let trigger_id = use_unique_id();
    let popup_id = use_unique_id();
    let title_id = use_unique_id();
    let desc_id = use_unique_id();
    let has_title = use_signal(|| false);
    let has_desc = use_signal(|| false);

    use_context_provider(|| PopoverCtx {
        open,
        set_open,
        root_id,
        trigger_id,
        popup_id,
        title_id,
        desc_id,
        has_title,
        has_desc,
    });

    let rid = root_id.read().clone();
    let is_open = open();
    rsx! {
        div {
            id: "{rid}",
            "data-slot": "popover",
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
    /// Trigger label.
    pub children: Element,
}

/// Button toggling the popover surface.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<PopoverCtx>();
    let is_open = (ctx.open)();
    let tid = ctx.trigger_id.read().clone();
    let pid = ctx.popup_id.read().clone();

    rsx! {
        button {
            id: "{tid}",
            r#type: "button",
            aria_haspopup: "dialog",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            "data-slot": "popover-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onclick: move |evt| {
                evt.stop_propagation();
                ctx.set_open.call(!(ctx.open)());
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
    /// Offset gap between trigger and popup in pixels.
    #[props(default = 6.0)]
    pub side_offset: f64,
    /// Automatically flip/shift within the viewport using `use_floating` on `wasm32`.
    #[props(default = true)]
    pub auto_position: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Popover contents.
    pub children: Element,
}

/// Floating popover dialog surface with Escape and outside-click dismissal.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<PopoverCtx>();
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
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
    });
    use_outside_dismiss_when(ctx.root_id, ctx.open, move || {
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
    });

    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    let tid = ctx.title_id.read().clone();
    let did = ctx.desc_id.read().clone();
    let labelledby = (*ctx.has_title.read()).then_some(tid);
    let describedby = (*ctx.has_desc.read()).then_some(did);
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
            role: "dialog",
            aria_labelledby: labelledby,
            aria_describedby: describedby,
            "data-slot": "popover-popup",
            "data-state": "open",
            "data-open": data_flag(true),
            "data-side": side_attr,
            "data-align": align_attr,
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Heading text.
    pub children: Element,
}

/// Accessible popover heading linked via `aria-labelledby`.
#[component]
pub fn Title(props: TitleProps) -> Element {
    let mut ctx = use_context::<PopoverCtx>();
    use_effect(move || {
        if !*ctx.has_title.peek() {
            ctx.has_title.set(true);
        }
    });
    use_drop(move || {
        if *ctx.has_title.peek() {
            ctx.has_title.set(false);
        }
    });
    let tid = ctx.title_id.read().clone();
    rsx! {
        div { id: "{tid}", "data-slot": "popover-title", ..props.attributes, {props.children} }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting copy.
    pub children: Element,
}

/// Accessible popover description linked via `aria-describedby`.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let mut ctx = use_context::<PopoverCtx>();
    use_effect(move || {
        if !*ctx.has_desc.peek() {
            ctx.has_desc.set(true);
        }
    });
    use_drop(move || {
        if *ctx.has_desc.peek() {
            ctx.has_desc.set(false);
        }
    });
    let did = ctx.desc_id.read().clone();
    rsx! {
        p { id: "{did}", "data-slot": "popover-description", ..props.attributes, {props.children} }
    }
}

/// Props for [`Close`].
#[derive(Props, Clone, PartialEq)]
pub struct CloseProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Close button label.
    pub children: Element,
}

/// Button closing the parent popover.
#[component]
pub fn Close(props: CloseProps) -> Element {
    let ctx = use_context::<PopoverCtx>();
    rsx! {
        button {
            r#type: "button",
            "data-slot": "popover-close",
            onclick: move |_| ctx.set_open.call(false),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching Radix/shadcn naming (`Popover::Content`).
pub use Popup as Content;
