//! Draggable, keyboard-accessible [`Thumb`] component for [`super`].

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::context::{SliderCtx, capture_pointer, release_pointer, round_step};
use crate::core::{aria_bool, data_flag, merge_attributes};

/// Props for [`Thumb`].
#[derive(Props, Clone, PartialEq)]
pub struct ThumbProps {
    /// Zero-based thumb index (`0` for single slider or range start, `1` for range end).
    #[props(default = 0)]
    pub index: usize,
    /// Optional accessible label for this thumb.
    #[props(default)]
    pub aria_label: Option<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Focusable draggable slider handle exposing `role="slider"` and keyboard stepping.
#[component]
pub fn Thumb(props: ThumbProps) -> Element {
    let mut ctx = use_context::<SliderCtx>();
    let idx = props.index;
    use_drop(move || ctx.unregister_thumb_mounted(idx));

    let is_disabled = (ctx.disabled)();
    let (min, max, horiz) = (*ctx.min.read(), *ctx.max.read(), *ctx.horizontal.read());
    let (current, vmin, vmax) = match *ctx.range.read() {
        Some((lo, hi)) if idx == 0 => (lo, min, hi),
        Some((lo, hi)) => (hi, lo, max),
        None => ((ctx.value)(), min, max),
    };
    let orientation = if horiz { "horizontal" } else { "vertical" };
    let pct = ctx.pct(current);
    let pos_style = if horiz { format!("left: {pct}%;") } else { format!("bottom: {pct}%;") };
    let id = ctx.thumb_id(idx);
    let base_attrs = vec![
        Attribute::new("id", id, None, false),
        Attribute::new("style", pos_style, None, false),
    ];
    let merged = merge_attributes(vec![base_attrs, props.attributes]);

    rsx! {
        button {
            r#type: "button",
            role: "slider",
            aria_label: props.aria_label,
            aria_orientation: orientation,
            aria_valuemin: "{vmin}",
            aria_valuemax: "{vmax}",
            aria_valuenow: "{current}",
            disabled: is_disabled,
            tabindex: if is_disabled { "-1" } else { "0" },
            "data-slot": "slider-thumb",
            "data-orientation": orientation,
            "data-disabled": data_flag(is_disabled),
            "data-dragging": aria_bool(*ctx.dragging.read()),
            "data-index": "{idx}",
            onmounted: move |evt| ctx.register_thumb_mounted(idx, evt.data()),
            onpointerdown: move |evt: PointerEvent| {
                if !(ctx.disabled)() {
                    evt.stop_propagation();
                    let thumb_id = format!("{}-thumb-{idx}", ctx.track_id.peek());
                    capture_pointer(&thumb_id, evt.data().pointer_id());
                    ctx.active_thumb.set(Some(idx));
                    ctx.dragging.set(true);
                }
            },
            onpointerup: move |evt: PointerEvent| {
                let thumb_id = format!("{}-thumb-{idx}", ctx.track_id.peek());
                release_pointer(&thumb_id, evt.data().pointer_id());
                ctx.clear_drag();
            },
            onpointercancel: move |_| ctx.clear_drag(),
            onlostpointercapture: move |_| ctx.clear_drag(),
            onkeydown: move |evt: KeyboardEvent| handle_thumb_keydown(&mut ctx, idx, &evt),
            ..merged,
        }
    }
}

fn handle_thumb_keydown(ctx: &mut SliderCtx, idx: usize, evt: &KeyboardEvent) {
    if (ctx.disabled)() {
        return;
    }
    let (lo, hi, step) = (*ctx.min.peek(), *ctx.max.peek(), *ctx.step.peek());
    let cur = match *ctx.range.peek() {
        Some((r_lo, _)) if idx == 0 => r_lo,
        Some((_, r_hi)) => r_hi,
        None => (ctx.value)(),
    };
    let mult = if evt.modifiers().shift() { 10.0 } else { 1.0 };
    let next_opt = match evt.key() {
        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => Some(cur + step * mult),
        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => Some(cur - step * mult),
        Key::Named(NamedKey::PageUp) => Some(cur + step * 10.0),
        Key::Named(NamedKey::PageDown) => Some(cur - step * 10.0),
        Key::Named(NamedKey::Home) => Some(lo),
        Key::Named(NamedKey::End) => Some(hi),
        _ => None,
    };
    if let Some(raw) = next_opt {
        evt.prevent_default();
        ctx.update_value(idx, ctx.clamp(round_step(raw)));
    }
}
