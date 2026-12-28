//! Numeric saturation/value inputs and preview swatch for `color_picker`.

use dioxus::prelude::*;

use super::color::HsvColor;
use super::components::ColorCtx;
use crate::core::merge_attributes;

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
                if !(ctx.disabled)()
                    && let Ok(v) = evt.value().parse::<f64>()
                {
                    let cur = (ctx.color)();
                    ctx.set_color.call(HsvColor::new(cur.h, v / 100.0, cur.v));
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
                if !(ctx.disabled)()
                    && let Ok(v) = evt.value().parse::<f64>()
                {
                    let cur = (ctx.color)();
                    ctx.set_color.call(HsvColor::new(cur.h, cur.s, v / 100.0));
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
    let style = format!("background-color: {hex};");
    let merged =
        merge_attributes(vec![vec![Attribute::new("style", style, None, false)], props.attributes]);
    rsx! {
        span {
            role: "img",
            aria_label: "Selected color {hex}",
            "data-slot": "color-swatch",
            ..merged,
        }
    }
}
