//! Accessible slider primitives supporting single-value and dual-thumb range modes.

mod context;
mod thumb;

use dioxus::prelude::*;

use self::context::{SliderCtx, capture_pointer, release_pointer, use_sync_slider_ctx};
pub use self::thumb::{Thumb, ThumbProps};
use crate::core::{Orientation, data_flag, merge_attributes, use_controlled};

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
    let range = use_memo(|| None::<(f64, f64)>);
    use_sync_slider_ctx(
        value,
        set_value,
        range,
        Callback::default(),
        (min, max, step, props.horizontal),
        props.disabled,
    );

    let orientation =
        if props.horizontal { Orientation::Horizontal } else { Orientation::Vertical };
    rsx! {
        div {
            role: "group",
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
    /// Controlled `(low, high)` range values.
    #[props(default)]
    pub value: ReadSignal<Option<(f64, f64)>>,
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
    let mut bounds = use_signal(|| (min, max));
    use_effect(use_reactive!(|(min, max)| {
        let cur = *bounds.peek();
        if cur.0.to_bits() != min.to_bits() || cur.1.to_bits() != max.to_bits() {
            bounds.set((min, max));
        }
    }));
    let init_pair = props.value.cloned().unwrap_or(props.default_value);
    let lo = init_pair.0.clamp(min, max);
    let hi = init_pair.1.clamp(lo, max);
    let (value, set_value) =
        use_controlled(ReadSignal::new(use_signal(|| None)), lo, Callback::default());
    let mut internal = use_signal(|| (lo, hi));
    let controlled = props.value;
    let range = use_memo(move || {
        let (c_min, c_max) = *bounds.read();
        let (r_lo, r_hi) = controlled.cloned().unwrap_or_else(|| *internal.read());
        let nl = if r_lo.is_finite() { r_lo.clamp(c_min, c_max) } else { c_min };
        let nh = if r_hi.is_finite() { r_hi.clamp(nl, c_max) } else { nl };
        Some((nl, nh))
    });
    let on_change = props.on_value_change;
    let set_range = use_callback(move |next: (f64, f64)| {
        if controlled.peek().is_none() {
            internal.set(next);
        }
        on_change.call(next);
    });
    use_sync_slider_ctx(
        value,
        set_value,
        range,
        set_range,
        (min, max, step, props.horizontal),
        props.disabled,
    );

    let orientation =
        if props.horizontal { Orientation::Horizontal } else { Orientation::Vertical };
    rsx! {
        div {
            role: "group",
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
    let orientation = if *ctx.horizontal.read() { "horizontal" } else { "vertical" };
    let tid = ctx.track_id.read().clone();
    rsx! {
        div {
            id: "{tid}",
            "data-slot": "slider-track",
            "data-orientation": orientation,
            "data-disabled": data_flag((ctx.disabled)()),
            onmounted: move |evt| ctx.register_track_mounted(evt.data()),
            onpointerdown: move |evt: PointerEvent| {
                if !(ctx.disabled)() {
                    let tid = ctx.track_id.peek().clone();
                    capture_pointer(&tid, evt.data().pointer_id());
                    ctx.dragging.set(true);
                    let c = evt.client_coordinates();
                    ctx.set_from_client(c.x, c.y, true);
                }
            },
            onpointermove: move |evt: PointerEvent| {
                if *ctx.dragging.peek() && !(ctx.disabled)() {
                    let c = evt.client_coordinates();
                    ctx.set_from_client(c.x, c.y, false);
                }
            },
            onpointerup: move |evt: PointerEvent| {
                let tid = ctx.track_id.peek().clone();
                release_pointer(&tid, evt.data().pointer_id());
                ctx.clear_drag();
            },
            onpointercancel: move |_| ctx.clear_drag(),
            onlostpointercapture: move |_| ctx.clear_drag(),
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
    let horiz = *ctx.horizontal.read();
    let orientation = if horiz { "horizontal" } else { "vertical" };
    let style = if horiz {
        format!("left: {start_pct}%; width: {size_pct}%;")
    } else {
        format!("bottom: {start_pct}%; height: {size_pct}%;")
    };
    let merged =
        merge_attributes(vec![vec![Attribute::new("style", style, None, false)], props.attributes]);
    rsx! {
        div {
            "data-slot": "slider-indicator",
            "data-orientation": orientation,
            "data-disabled": data_flag((ctx.disabled)()),
            ..merged,
        }
    }
}
