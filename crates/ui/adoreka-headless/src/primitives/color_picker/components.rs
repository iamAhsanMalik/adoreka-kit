//! Compound RSX components for `color_picker` primitives.

use std::rc::Rc;

use dioxus::prelude::*;

use super::color::HsvColor;
use super::pointer::{
    MAX_HUE, capture_pointer, release_pointer, step_area_key, step_hue_key, with_element_rect,
};
use crate::core::{aria_bool, data_flag, merge_attributes, use_controlled, use_unique_id};

#[derive(Clone, Copy)]
pub(super) struct ColorCtx {
    pub color: Memo<HsvColor>,
    pub set_color: Callback<HsvColor>,
    pub disabled: ReadSignal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled HSV color value.
    pub value: ReadSignal<Option<HsvColor>>,
    /// Default color when uncontrolled.
    #[props(default)]
    pub default_value: HsvColor,
    /// Disables interaction.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when the color changes.
    #[props(default)]
    pub on_value_change: Callback<HsvColor>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Area`], [`HueSlider`], inputs, and [`super::Swatch`].
    pub children: Element,
}

/// Top-level color picker container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (color, set_color) =
        use_controlled(props.value, props.default_value, props.on_value_change);
    use_context_provider(|| ColorCtx { color, set_color, disabled: props.disabled });
    let hex = color().to_hex();
    rsx! {
        div {
            role: "group",
            aria_label: "Color picker",
            "data-slot": "color-picker",
            "data-color": "{hex}",
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Area`].
#[derive(Props, Clone, PartialEq)]
pub struct AreaProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional child [`Thumb`].
    #[props(default)]
    pub children: Element,
}

/// 2D saturation/value adjustment surface (`role="application"`, arrow-key nudging).
#[component]
pub fn Area(props: AreaProps) -> Element {
    let ctx = use_context::<ColorCtx>();
    let area_id = use_unique_id();
    let mut area_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let mut dragging = use_signal(|| false);
    let c = (ctx.color)();
    let is_disabled = (ctx.disabled)();
    let aid = area_id.read().clone();
    let style = format!("background-color: hsl({}, 100%, 50%);", c.h);
    let base_attrs =
        vec![Attribute::new("id", aid, None, false), Attribute::new("style", style, None, false)];
    let merged = merge_attributes(vec![base_attrs, props.attributes]);
    let update_from_pointer = move |evt: PointerEvent| {
        let p = evt.client_coordinates();
        with_element_rect(area_mounted, area_id, move |left, top, width, height| {
            if width > 0.0 && height > 0.0 {
                let cur = (ctx.color)();
                let s = ((p.x - left) / width).clamp(0.0, 1.0);
                let v = (1.0 - (p.y - top) / height).clamp(0.0, 1.0);
                ctx.set_color.call(HsvColor::new(cur.h, s, v));
            }
        });
    };
    let s_pct = (c.s * 100.0).round() as i32;
    let v_pct = (c.v * 100.0).round() as i32;
    rsx! {
        div {
            role: "application",
            aria_roledescription: "2D Slider",
            aria_label: "Color saturation and brightness, saturation {s_pct}%, brightness {v_pct}%",
            tabindex: if is_disabled { "-1" } else { "0" },
            "data-slot": "color-area",
            "data-disabled": data_flag(is_disabled),
            "data-dragging": aria_bool(*dragging.read()),
            onmounted: move |evt| {
                if let Ok(mut slot) = area_mounted.try_write() {
                    *slot = Some(evt.data());
                }
            },
            onpointerdown: move |evt: PointerEvent| {
                if !(ctx.disabled)() {
                    let aid = area_id.peek().clone();
                    capture_pointer(&aid, evt.data().pointer_id());
                    dragging.set(true);
                    update_from_pointer(evt);
                }
            },
            onpointermove: move |evt: PointerEvent| {
                if *dragging.peek() && !(ctx.disabled)() {
                    update_from_pointer(evt);
                }
            },
            onpointerup: move |evt: PointerEvent| {
                let aid = area_id.peek().clone();
                release_pointer(&aid, evt.data().pointer_id());
                dragging.set(false);
            },
            onpointercancel: move |_| dragging.set(false),
            onlostpointercapture: move |_| dragging.set(false),
            onkeydown: move |evt: KeyboardEvent| {
                if (ctx.disabled)() {
                    return;
                }
                if let Some(next) = step_area_key((ctx.color)(), &evt.key(), evt.modifiers().shift())
                {
                    evt.prevent_default();
                    ctx.set_color.call(next);
                }
            },
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`HueSlider`].
#[derive(Props, Clone, PartialEq)]
pub struct HueSliderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Keyboard-accessible hue slider (`role="slider"`, `0..=359`).
#[component]
pub fn HueSlider(props: HueSliderProps) -> Element {
    let ctx = use_context::<ColorCtx>();
    let hue_id = use_unique_id();
    let mut hue_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let mut dragging = use_signal(|| false);
    let c = (ctx.color)();
    let is_disabled = (ctx.disabled)();
    let hue_round = c.h.round() as i32;
    let hid = hue_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", hid, None, false)], props.attributes]);
    let update_hue = move |evt: PointerEvent| {
        let px = evt.client_coordinates().x;
        with_element_rect(hue_mounted, hue_id, move |left, _, width, _| {
            if width > 0.0 {
                let cur = (ctx.color)();
                let h = ((px - left) / width).clamp(0.0, 1.0) * MAX_HUE;
                ctx.set_color.call(HsvColor::new(h, cur.s, cur.v));
            }
        });
    };
    rsx! {
        button {
            r#type: "button",
            role: "slider",
            aria_label: "Hue",
            aria_orientation: "horizontal",
            aria_valuemin: "0",
            aria_valuemax: "359",
            aria_valuenow: "{hue_round}",
            aria_valuetext: "{hue_round}°",
            disabled: is_disabled,
            "data-slot": "color-hue-slider",
            "data-disabled": data_flag(is_disabled),
            "data-dragging": aria_bool(*dragging.read()),
            onmounted: move |evt| {
                if let Ok(mut slot) = hue_mounted.try_write() {
                    *slot = Some(evt.data());
                }
            },
            onpointerdown: move |evt: PointerEvent| {
                if !(ctx.disabled)() {
                    let hid = hue_id.peek().clone();
                    capture_pointer(&hid, evt.data().pointer_id());
                    dragging.set(true);
                    update_hue(evt);
                }
            },
            onpointermove: move |evt: PointerEvent| {
                if *dragging.peek() && !(ctx.disabled)() {
                    update_hue(evt);
                }
            },
            onpointerup: move |evt: PointerEvent| {
                let hid = hue_id.peek().clone();
                release_pointer(&hid, evt.data().pointer_id());
                dragging.set(false);
            },
            onpointercancel: move |_| dragging.set(false),
            onlostpointercapture: move |_| dragging.set(false),
            onkeydown: move |evt: KeyboardEvent| {
                if (ctx.disabled)() {
                    return;
                }
                let cur = (ctx.color)();
                if let Some(next_h) = step_hue_key(cur.h, &evt.key(), evt.modifiers().shift()) {
                    evt.prevent_default();
                    ctx.set_color.call(HsvColor::new(next_h, cur.s, cur.v));
                }
            },
            ..merged,
        }
    }
}

/// Props for [`Thumb`].
#[derive(Props, Clone, PartialEq)]
pub struct ThumbProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Decorative indicator thumb positioned inside [`Area`].
#[component]
pub fn Thumb(props: ThumbProps) -> Element {
    let ctx = use_context::<ColorCtx>();
    let c = (ctx.color)();
    let left = c.s * 100.0;
    let top = (1.0 - c.v) * 100.0;
    let style = format!("left: {left}%; top: {top}%;");
    let merged =
        merge_attributes(vec![vec![Attribute::new("style", style, None, false)], props.attributes]);
    rsx! {
        span {
            aria_hidden: "true",
            "data-slot": "color-thumb",
            ..merged,
        }
    }
}
