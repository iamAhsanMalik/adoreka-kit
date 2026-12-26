//! Accessible slider primitives supporting single-value and dual-thumb range modes.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{Orientation, data_flag, use_controlled};

#[derive(Clone, Copy)]
struct SliderCtx {
    value: Memo<f64>,
    set_value: Callback<f64>,
    range: Signal<Option<(f64, f64)>>,
    on_range_change: Callback<(f64, f64)>,
    min: f64,
    max: f64,
    step: f64,
    horizontal: bool,
    disabled: ReadSignal<bool>,
}

impl SliderCtx {
    fn clamp(&self, v: f64) -> f64 {
        if v.is_finite() { v.clamp(self.min, self.max) } else { self.min }
    }

    fn pct(&self, v: f64) -> f64 {
        let span = self.max - self.min;
        if span <= 0.0 { 0.0 } else { ((v - self.min) / span).clamp(0.0, 1.0) * 100.0 }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled scalar value.
    pub value: ReadSignal<Option<f64>>,
    /// Initial scalar value when uncontrolled.
    #[props(default = 0.0)]
    pub default_value: f64,
    /// Minimum bound.
    #[props(default = 0.0)]
    pub min: f64,
    /// Maximum bound.
    #[props(default = 100.0)]
    pub max: f64,
    /// Keyboard step increment.
    #[props(default = 1.0)]
    pub step: f64,
    /// Horizontal orientation when `true`, vertical when `false`.
    #[props(default = true)]
    pub horizontal: bool,
    /// Disables interaction.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when the scalar value changes.
    #[props(default)]
    pub on_value_change: Callback<f64>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Track`], [`Indicator`], and [`Thumb`] elements.
    pub children: Element,
}

/// Single-value slider container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let min = if props.min.is_finite() { props.min } else { 0.0 };
    let max = if props.max.is_finite() && props.max > min { props.max } else { min + 100.0 };
    let step = if props.step.is_finite() && props.step > 0.0 { props.step } else { 1.0 };
    let (value, set_value) =
        use_controlled(props.value, props.default_value.clamp(min, max), props.on_value_change);
    let range = use_signal(|| None::<(f64, f64)>);

    use_context_provider(|| SliderCtx {
        value,
        set_value,
        range,
        on_range_change: Callback::default(),
        min,
        max,
        step,
        horizontal: props.horizontal,
        disabled: props.disabled,
    });

    let orientation =
        if props.horizontal { Orientation::Horizontal } else { Orientation::Vertical };
    rsx! {
        div {
            "data-slot": "slider",
            "data-orientation": orientation.as_str(),
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Range`].
#[derive(Props, Clone, PartialEq)]
pub struct RangeProps {
    /// Initial `(low, high)` range values.
    #[props(default = (20.0, 80.0))]
    pub default_value: (f64, f64),
    /// Minimum bound.
    #[props(default = 0.0)]
    pub min: f64,
    /// Maximum bound.
    #[props(default = 100.0)]
    pub max: f64,
    /// Keyboard step increment.
    #[props(default = 1.0)]
    pub step: f64,
    /// Horizontal orientation when `true`, vertical when `false`.
    #[props(default = true)]
    pub horizontal: bool,
    /// Disables interaction.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when either range bound changes.
    #[props(default)]
    pub on_value_change: Callback<(f64, f64)>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Track`], [`Indicator`], and [`Thumb`] elements.
    pub children: Element,
}

/// Dual-thumb range slider container.
#[component]
pub fn Range(props: RangeProps) -> Element {
    let min = if props.min.is_finite() { props.min } else { 0.0 };
    let max = if props.max.is_finite() && props.max > min { props.max } else { min + 100.0 };
    let step = if props.step.is_finite() && props.step > 0.0 { props.step } else { 1.0 };
    let lo = props.default_value.0.clamp(min, max);
    let hi = props.default_value.1.clamp(lo, max);
    let (value, set_value) =
        use_controlled(ReadSignal::new(use_signal(|| None)), lo, Callback::default());
    let range = use_signal(|| Some((lo, hi)));

    use_context_provider(|| SliderCtx {
        value,
        set_value,
        range,
        on_range_change: props.on_value_change,
        min,
        max,
        step,
        horizontal: props.horizontal,
        disabled: props.disabled,
    });

    let orientation =
        if props.horizontal { Orientation::Horizontal } else { Orientation::Vertical };
    rsx! {
        div {
            "data-slot": "slider-range",
            "data-orientation": orientation.as_str(),
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Track`].
#[derive(Props, Clone, PartialEq)]
pub struct TrackProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Track children ([`Indicator`], [`Thumb`]).
    pub children: Element,
}

/// Slider rail element wrapping [`Indicator`] and [`Thumb`].
#[component]
pub fn Track(props: TrackProps) -> Element {
    let ctx = use_context::<SliderCtx>();
    let orientation = if ctx.horizontal { "horizontal" } else { "vertical" };
    rsx! {
        div {
            "data-slot": "slider-track",
            "data-orientation": orientation,
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Filled progress segment reflecting current value or range bounds.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<SliderCtx>();
    let (start_pct, size_pct) = if let Some((lo, hi)) = *ctx.range.read() {
        let s = ctx.pct(lo);
        (s, (ctx.pct(hi) - s).max(0.0))
    } else {
        (0.0, ctx.pct((ctx.value)()))
    };
    let style = if ctx.horizontal {
        format!("left: {start_pct}%; width: {size_pct}%;")
    } else {
        format!("bottom: {start_pct}%; height: {size_pct}%;")
    };
    rsx! {
        div {
            "data-slot": "slider-indicator",
            style: "{style}",
            ..props.attributes,
        }
    }
}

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
    let is_disabled = (ctx.disabled)();
    let current = match *ctx.range.read() {
        Some((lo, hi)) => {
            if props.index == 0 {
                lo
            } else {
                hi
            }
        }
        None => (ctx.value)(),
    };
    let orientation = if ctx.horizontal { "horizontal" } else { "vertical" };
    let pct = ctx.pct(current);
    let pos_style =
        if ctx.horizontal { format!("left: {pct}%;") } else { format!("bottom: {pct}%;") };

    rsx! {
        button {
            r#type: "button",
            role: "slider",
            aria_label: props.aria_label,
            aria_orientation: orientation,
            aria_valuemin: "{ctx.min}",
            aria_valuemax: "{ctx.max}",
            aria_valuenow: "{current}",
            disabled: is_disabled,
            "data-slot": "slider-thumb",
            style: "{pos_style}",
            onkeydown: move |evt: KeyboardEvent| {
                if is_disabled {
                    return;
                }
                let big = ctx.step * 10.0;
                let next_opt = match evt.key() {
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => Some(current + ctx.step),
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => Some(current - ctx.step),
                    Key::Named(NamedKey::PageUp) => Some(current + big),
                    Key::Named(NamedKey::PageDown) => Some(current - big),
                    Key::Named(NamedKey::Home) => Some(ctx.min),
                    Key::Named(NamedKey::End) => Some(ctx.max),
                    _ => None,
                };
                if let Some(raw) = next_opt {
                    evt.prevent_default();
                    let clamped = ctx.clamp(raw);
                    let current_range = *ctx.range.read();
                    if let Some((lo, hi)) = current_range {
                        let pair = if props.index == 0 {
                            (clamped.min(hi), hi)
                        } else {
                            (lo, clamped.max(lo))
                        };
                        ctx.range.set(Some(pair));
                        ctx.on_range_change.call(pair);
                    } else {
                        ctx.set_value.call(clamped);
                    }
                }
            },
            ..props.attributes,
        }
    }
}
