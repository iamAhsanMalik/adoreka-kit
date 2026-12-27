//! Accessible slider primitives supporting single-value and dual-thumb range modes.

mod context;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use self::context::{SliderCtx, use_sync_slider_ctx};
use crate::core::{Orientation, aria_bool, data_flag, merge_attributes, use_controlled};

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
    let init_pair = props.value.cloned().unwrap_or(props.default_value);
    let lo = init_pair.0.clamp(min, max);
    let hi = init_pair.1.clamp(lo, max);
    let (value, set_value) =
        use_controlled(ReadSignal::new(use_signal(|| None)), lo, Callback::default());
    let mut range = use_signal(|| Some((lo, hi)));
    let controlled = props.value;
    use_effect(move || {
        if let Some((c_lo, c_hi)) = controlled.cloned() {
            let nl = c_lo.clamp(min, max);
            let nh = c_hi.clamp(nl, max);
            if *range.peek() != Some((nl, nh)) {
                range.set(Some((nl, nh)));
            }
        }
    });
    use_sync_slider_ctx(
        value,
        set_value,
        range,
        props.on_value_change,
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
            onlostpointercapture: move |_| ctx.dragging.set(false),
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
    let (min, max, horiz) = (*ctx.min.read(), *ctx.max.read(), *ctx.horizontal.read());
    let (current, vmin, vmax) = match *ctx.range.read() {
        Some((lo, hi)) if props.index == 0 => (lo, min, hi),
        Some((lo, hi)) => (hi, lo, max),
        None => ((ctx.value)(), min, max),
    };
    let orientation = if horiz { "horizontal" } else { "vertical" };
    let pct = ctx.pct(current);
    let pos_style = if horiz { format!("left: {pct}%;") } else { format!("bottom: {pct}%;") };
    let merged = merge_attributes(vec![
        vec![Attribute::new("style", pos_style, None, false)],
        props.attributes,
    ]);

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
            "data-index": "{props.index}",
            onkeydown: move |evt: KeyboardEvent| {
                if (ctx.disabled)() {
                    return;
                }
                let (lo, hi, step) = (*ctx.min.peek(), *ctx.max.peek(), *ctx.step.peek());
                let cur = match *ctx.range.peek() {
                    Some((r_lo, _)) if props.index == 0 => r_lo,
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
                    ctx.update_value(props.index, ctx.clamp(raw));
                }
            },
            ..merged,
        }
    }
}
