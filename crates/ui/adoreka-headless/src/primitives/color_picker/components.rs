//! Compound RSX components for `color_picker` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::color::HsvColor;
use crate::core::{data_flag, dom, use_controlled, use_unique_id};

#[derive(Clone, Copy)]
struct ColorCtx {
    color: Memo<HsvColor>,
    set_color: Callback<HsvColor>,
    disabled: ReadSignal<bool>,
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
    /// Child [`Area`], [`HueSlider`], inputs, and [`Swatch`].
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
    let mut dragging = use_signal(|| false);
    let c = (ctx.color)();
    let is_disabled = (ctx.disabled)();
    let aid = area_id.read().clone();
    let update_from_pointer = move |evt: PointerEvent| {
        if let Some((left, top, width, height)) = dom::get_element_rect(&area_id.peek())
            && width > 0.0
            && height > 0.0
        {
            let p = evt.client_coordinates();
            let s = ((p.x - left) / width).clamp(0.0, 1.0);
            let v = (1.0 - (p.y - top) / height).clamp(0.0, 1.0);
            ctx.set_color.call(HsvColor::new(c.h, s, v));
        }
    };
    rsx! {
        div {
            id: "{aid}",
            role: "application",
            aria_label: "Color saturation and brightness",
            tabindex: if is_disabled { "-1" } else { "0" },
            "data-slot": "color-area",
            style: "background-color: hsl({c.h}, 100%, 50%);",
            onpointerdown: move |evt: PointerEvent| {
                if !is_disabled {
                    dragging.set(true);
                    update_from_pointer(evt);
                }
            },
            onpointermove: move |evt: PointerEvent| {
                if *dragging.peek() && !is_disabled {
                    update_from_pointer(evt);
                }
            },
            onpointerup: move |_| dragging.set(false),
            onpointercancel: move |_| dragging.set(false),
            onkeydown: move |evt: KeyboardEvent| {
                if is_disabled {
                    return;
                }
                let next = match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => HsvColor::new(c.h, c.s + 0.05, c.v),
                    Key::Named(NamedKey::ArrowLeft) => HsvColor::new(c.h, c.s - 0.05, c.v),
                    Key::Named(NamedKey::ArrowUp) => HsvColor::new(c.h, c.s, c.v + 0.05),
                    Key::Named(NamedKey::ArrowDown) => HsvColor::new(c.h, c.s, c.v - 0.05),
                    _ => return,
                };
                evt.prevent_default();
                ctx.set_color.call(next);
            },
            ..props.attributes,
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

/// Keyboard-accessible hue slider (`role="slider"`, `0..=360`).
#[component]
pub fn HueSlider(props: HueSliderProps) -> Element {
    let ctx = use_context::<ColorCtx>();
    let hue_id = use_unique_id();
    let mut dragging = use_signal(|| false);
    let c = (ctx.color)();
    let is_disabled = (ctx.disabled)();
    let hue_round = c.h.round() as i32;
    let hid = hue_id.read().clone();
    let update_hue = move |evt: PointerEvent| {
        if let Some((left, _, width, _)) = dom::get_element_rect(&hue_id.peek())
            && width > 0.0
        {
            let h = ((evt.client_coordinates().x - left) / width).clamp(0.0, 1.0) * 360.0;
            ctx.set_color.call(HsvColor::new(h, c.s, c.v));
        }
    };
    rsx! {
        button {
            id: "{hid}",
            r#type: "button",
            role: "slider",
            aria_label: "Hue",
            aria_valuemin: "0",
            aria_valuemax: "360",
            aria_valuenow: "{hue_round}",
            disabled: is_disabled,
            "data-slot": "color-hue-slider",
            onpointerdown: move |evt: PointerEvent| {
                if !is_disabled {
                    dragging.set(true);
                    update_hue(evt);
                }
            },
            onpointermove: move |evt: PointerEvent| {
                if *dragging.peek() && !is_disabled {
                    update_hue(evt);
                }
            },
            onpointerup: move |_| dragging.set(false),
            onpointercancel: move |_| dragging.set(false),
            onkeydown: move |evt: KeyboardEvent| {
                if is_disabled {
                    return;
                }
                let delta = match evt.key() {
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => 5.0,
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => -5.0,
                    _ => return,
                };
                evt.prevent_default();
                ctx.set_color.call(HsvColor::new(c.h + delta, c.s, c.v));
            },
            ..props.attributes,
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
    rsx! {
        span {
            aria_hidden: "true",
            "data-slot": "color-thumb",
            style: "left: {left}%; top: {top}%;",
            ..props.attributes,
        }
    }
}

/// Props for [`SaturationInput`].
#[derive(Props, Clone, PartialEq)]
pub struct SaturationInputProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Numeric saturation input (`0..=100`).
#[component]
pub fn SaturationInput(props: SaturationInputProps) -> Element {
    let ctx = use_context::<ColorCtx>();
    let c = (ctx.color)();
    let pct = (c.s * 100.0).round() as i32;
    rsx! {
        input {
            r#type: "number",
            aria_label: "Saturation percent",
            min: "0",
            max: "100",
            value: "{pct}",
            disabled: (ctx.disabled)(),
            "data-slot": "color-saturation-input",
            oninput: move |evt| {
                if let Ok(v) = evt.value().parse::<f64>() {
                    ctx.set_color.call(HsvColor::new(c.h, v / 100.0, c.v));
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`ValueInput`].
#[derive(Props, Clone, PartialEq)]
pub struct ValueInputProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Numeric brightness/value input (`0..=100`).
#[component]
pub fn ValueInput(props: ValueInputProps) -> Element {
    let ctx = use_context::<ColorCtx>();
    let c = (ctx.color)();
    let pct = (c.v * 100.0).round() as i32;
    rsx! {
        input {
            r#type: "number",
            aria_label: "Value percent",
            min: "0",
            max: "100",
            value: "{pct}",
            disabled: (ctx.disabled)(),
            "data-slot": "color-value-input",
            oninput: move |evt| {
                if let Ok(v) = evt.value().parse::<f64>() {
                    ctx.set_color.call(HsvColor::new(c.h, c.s, v / 100.0));
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Swatch`].
#[derive(Props, Clone, PartialEq)]
pub struct SwatchProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Live preview swatch displaying the current hex color.
#[component]
pub fn Swatch(props: SwatchProps) -> Element {
    let ctx = use_context::<ColorCtx>();
    let hex = (ctx.color)().to_hex();
    rsx! {
        span {
            role: "img",
            aria_label: "Selected color {hex}",
            "data-slot": "color-swatch",
            style: "background-color: {hex};",
            ..props.attributes,
        }
    }
}
