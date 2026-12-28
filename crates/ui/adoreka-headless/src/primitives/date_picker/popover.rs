//! Trigger button and viewport-aware floating calendar popover for `date_picker`.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::DatePickerCtx;
use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    ContentAlign, ContentSide, FloatingOptions, aria_bool, merge_attributes, use_floating,
    use_focus_trap,
};

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label or icon.
    pub children: Element,
}

/// Button toggling the calendar popover.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<DatePickerCtx>();
    use_sync_explicit_id(ctx.trigger_id, &props.attributes);
    let is_open = (ctx.open)();
    let tid = ctx.trigger_id.read().clone();
    let pid = ctx.popup_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", tid, None, false)], props.attributes]);
    rsx! {
        button {
            r#type: "button",
            aria_haspopup: "dialog",
            aria_expanded: aria_bool(is_open),
            aria_controls: is_open.then_some(pid),
            disabled: (ctx.disabled)(),
            "data-slot": "date-picker-trigger",
            onclick: move |_| ctx.set_open.call(!(ctx.open)()),
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Popover`].
#[derive(Props, Clone, PartialEq)]
pub struct PopoverProps {
    /// Preferred side relative to the trigger.
    #[props(default)]
    pub side: ContentSide,
    /// Alignment along the trigger axis.
    #[props(default)]
    pub align: ContentAlign,
    /// Offset gap between trigger and calendar popup in pixels.
    #[props(default = 6.0)]
    pub side_offset: f64,
    /// Automatically flip/shift within the viewport using `use_floating` on `wasm32`.
    #[props(default = true)]
    pub auto_position: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Embedded calendar content.
    pub children: Element,
}

/// Calendar dialog popover container (`role="dialog"`).
#[component]
pub fn Popover(props: PopoverProps) -> Element {
    let ctx = use_context::<DatePickerCtx>();
    use_sync_explicit_id(ctx.popup_id, &props.attributes);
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
    use_focus_trap(ctx.popup_id, ctx.open);
    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    let placement = if props.auto_position { floating.read().clone() } else { None };
    let (side_attr, align_attr, style_attr) = match placement {
        Some(pos) => (pos.side.as_str(), pos.align.as_str(), Some(pos.style)),
        None => (props.side.as_str(), props.align.as_str(), None),
    };
    let mut base = vec![Attribute::new("id", pid, None, false)];
    if let Some(style) = style_attr {
        base.push(Attribute::new("style", style, None, false));
    }
    let merged = merge_attributes(vec![base, props.attributes]);
    rsx! {
        div {
            role: "dialog",
            aria_label: "Choose date",
            "data-slot": "date-picker-popover",
            "data-state": "open",
            "data-side": side_attr,
            "data-align": align_attr,
            onkeydown: move |evt: KeyboardEvent| {
                if evt.key() == Key::Named(NamedKey::Escape) {
                    evt.prevent_default();
                    ctx.set_open.call(false);
                }
            },
            ..merged,
            {props.children}
        }
    }
}
