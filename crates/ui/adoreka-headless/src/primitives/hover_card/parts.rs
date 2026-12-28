//! Floating [`Popup`] panel for `hover_card` primitives.

#[cfg(not(target_arch = "wasm32"))]
use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::HoverCardCtx;
use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    ContentAlign, ContentSide, FloatingOptions, data_flag, merge_attributes, use_animated_open,
    use_escape_layer, use_floating,
};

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
    let anim = use_animated_open(ctx.open);
    let auto_pos_prop = props.auto_position;
    let mut auto_pos = use_signal(|| auto_pos_prop);
    use_effect(use_reactive!(|(auto_pos_prop,)| {
        if *auto_pos.peek() != auto_pos_prop {
            auto_pos.set(auto_pos_prop);
        }
    }));
    let float_open = use_memo(move || *auto_pos.read() && anim.render());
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
        ctx.dismiss_immediately();
    });

    if !anim.render() {
        return rsx! {};
    }
    let is_open = (ctx.open)();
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
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-side": side_attr,
            "data-align": align_attr,
            onmounted: move |evt| anim.onmounted(evt.data()),
            onpointerenter: move |_| {
                ctx.cancel_close();
                ctx.popup_hovered.set(true);
                ctx.sync_open();
            },
            onmouseenter: move |_| {
                ctx.cancel_close();
                ctx.popup_hovered.set(true);
                ctx.sync_open();
            },
            onpointerleave: move |_| {
                ctx.popup_hovered.set(false);
                ctx.schedule_close();
            },
            onmouseleave: move |_| {
                ctx.popup_hovered.set(false);
                ctx.schedule_close();
            },
            onfocusin: move |_| {
                ctx.cancel_close();
                ctx.popup_focused.set(true);
                ctx.sync_open();
            },
            onfocusout: move |_| {
                ctx.popup_focused.set(false);
                ctx.schedule_close();
            },
            onkeydown: move |evt: KeyboardEvent| {
                #[cfg(not(target_arch = "wasm32"))]
                if matches!(evt.key(), Key::Named(NamedKey::Escape)) {
                    evt.prevent_default();
                    evt.stop_propagation();
                    ctx.dismiss_immediately();
                }
                #[cfg(target_arch = "wasm32")]
                let _ = (evt, ctx);
            },
            ..merged,
            {props.children}
        }
    }
}
