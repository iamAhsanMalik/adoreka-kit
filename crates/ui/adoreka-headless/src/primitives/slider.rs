//! Accessible slider primitives supporting single-value and dual-thumb range modes.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{Orientation, data_flag, dom, use_controlled, use_unique_id};

#[derive(Clone, Copy)]
struct SliderCtx {
    value: Memo<f64>,
    set_value: Callback<f64>,
    range: Signal<Option<(f64, f64)>>,
    on_range_change: Callback<(f64, f64)>,
    track_id: Signal<String>,
    dragging: Signal<bool>,
    min: f64,
    max: f64,
    step: f64,
    horizontal: bool,
    disabled: ReadSignal<bool>,
}

impl SliderCtx {
    fn normalize(min: f64, max: f64, step: f64) -> (f64, f64, f64) {
        let lo = if min.is_finite() { min } else { 0.0 };
        let hi = if max.is_finite() && max > lo { max } else { lo + 100.0 };
        let st = if step.is_finite() && step > 0.0 { step } else { 1.0 };
        (lo, hi, st)
    }

    fn update_value(&mut self, index: usize, clamped: f64) {
        let current_range = *self.range.peek();
        if let Some((lo, hi)) = current_range {
            let pair = if index == 0 { (clamped.min(hi), hi) } else { (lo, clamped.max(lo)) };
            self.range.set(Some(pair));
            self.on_range_change.call(pair);
        } else {
            self.set_value.call(clamped);
        }
    }

    fn clamp(&self, v: f64) -> f64 {
        if v.is_finite() { v.clamp(self.min, self.max) } else { self.min }
    }

    fn pct(&self, v: f64) -> f64 {
        let span = self.max - self.min;
        if span <= 0.0 { 0.0 } else { ((v - self.min) / span).clamp(0.0, 1.0) * 100.0 }
    }

    fn set_from_client(&mut self, client_x: f64, client_y: f64) {
        let Some((left, top, width, height)) = dom::get_element_rect(&self.track_id.peek()) else {
            return;
        };
        let ratio = if self.horizontal && width > 0.0 {
            ((client_x - left) / width).clamp(0.0, 1.0)
        } else if !self.horizontal && height > 0.0 {
            (1.0 - (client_y - top) / height).clamp(0.0, 1.0)
        } else {
            return;
        };
        let raw = self.min + ratio * (self.max - self.min);
        let snapped = self.clamp(((raw - self.min) / self.step).round() * self.step + self.min);
        let idx = self
            .range
            .peek()
            .map_or(0, |(lo, hi)| usize::from((snapped - lo).abs() > (snapped - hi).abs()));
        self.update_value(idx, snapped);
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
    let (min, max, step) = SliderCtx::normalize(props.min, props.max, props.step);
    let (value, set_value) =
        use_controlled(props.value, props.default_value.clamp(min, max), props.on_value_change);
    let range = use_signal(|| None::<(f64, f64)>);
    let track_id = use_unique_id();
    let dragging = use_signal(|| false);

    use_context_provider(|| SliderCtx {
        value,
        set_value,
        range,
        on_range_change: Callback::default(),
        track_id,
        dragging,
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
    let (min, max, step) = SliderCtx::normalize(props.min, props.max, props.step);
    let lo = props.default_value.0.clamp(min, max);
    let hi = props.default_value.1.clamp(lo, max);
    let (value, set_value) =
        use_controlled(ReadSignal::new(use_signal(|| None)), lo, Callback::default());
    let range = use_signal(|| Some((lo, hi)));
    let track_id = use_unique_id();
    let dragging = use_signal(|| false);

    use_context_provider(|| SliderCtx {
        value,
        set_value,
        range,
        on_range_change: props.on_value_change,
        track_id,
        dragging,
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
    let mut ctx = use_context::<SliderCtx>();
    let orientation = if ctx.horizontal { "horizontal" } else { "vertical" };
    let tid = ctx.track_id.read().clone();
    rsx! {
        div {
            id: "{tid}",
            "data-slot": "slider-track",
            "data-orientation": orientation,
            onpointerdown: move |evt: PointerEvent| {
                if !(ctx.disabled)() {
                    ctx.dragging.set(true);
                    let c = evt.client_coordinates();
                    ctx.set_from_client(c.x, c.y);
                }
            },
            onpointermove: move |evt: PointerEvent| {
                if *ctx.dragging.peek() && !(ctx.disabled)() {
                    let c = evt.client_coordinates();
                    ctx.set_from_client(c.x, c.y);
                }
            },
            onpointerup: move |_| ctx.dragging.set(false),
            onpointercancel: move |_| ctx.dragging.set(false),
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
        Some((lo, _)) if props.index == 0 => lo,
        Some((_, hi)) => hi,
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
                if is_disabled { return; }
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
                    ctx.update_value(props.index, ctx.clamp(raw));
                }
            },
            ..props.attributes,
        }
    }
}
