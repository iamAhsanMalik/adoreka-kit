//! Accessible scalar meter primitives (`role="meter"`).

use dioxus::prelude::*;

#[derive(Clone, Copy)]
struct MeterCtx {
    pct: Signal<f64>,
    label_id: Signal<String>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Current scalar value.
    pub value: f64,
    /// Minimum bound.
    #[props(default = 0.0)]
    pub min: f64,
    /// Maximum bound.
    #[props(default = 100.0)]
    pub max: f64,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Label`], [`Value`], [`Track`], and [`Indicator`] elements.
    pub children: Element,
}

/// Container exposing WAI-ARIA `role="meter"` semantics.
#[component]
pub fn Root(props: RootProps) -> Element {
    let min = if props.min.is_finite() { props.min } else { 0.0 };
    let max = if props.max.is_finite() && props.max > min { props.max } else { min + 100.0 };
    let value = if props.value.is_finite() { props.value.clamp(min, max) } else { min };
    let pct = ((value - min) / (max - min)) * 100.0;
    let mut pct_sig = use_signal(|| pct);
    use_effect(use_reactive!(|(pct,)| {
        if pct_sig.peek().to_bits() != pct.to_bits() {
            pct_sig.set(pct);
        }
    }));
    let label_id = crate::core::use_unique_id();

    use_context_provider(|| MeterCtx { pct: pct_sig, label_id });

    rsx! {
        div {
            role: "meter",
            "data-slot": "meter",
            aria_valuemin: "{min}",
            aria_valuemax: "{max}",
            aria_valuenow: "{value}",
            aria_labelledby: "{label_id}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Label`].
#[derive(Props, Clone, PartialEq)]
pub struct LabelProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Label text.
    pub children: Element,
}

/// Accessible label linked to the parent [`Root`] via `aria-labelledby`.
#[component]
pub fn Label(props: LabelProps) -> Element {
    let ctx = use_context::<MeterCtx>();
    rsx! {
        span {
            id: "{ctx.label_id}",
            "data-slot": "meter-label",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Value`].
#[derive(Props, Clone, PartialEq)]
pub struct ValueProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Displays the rounded percentage reading for the parent [`Root`].
#[component]
pub fn Value(props: ValueProps) -> Element {
    let ctx = use_context::<MeterCtx>();
    let pct = *ctx.pct.read();
    rsx! {
        span {
            "data-slot": "meter-value",
            ..props.attributes,
            "{pct:.0}%"
        }
    }
}

/// Props for [`Track`].
#[derive(Props, Clone, PartialEq)]
pub struct TrackProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Indicator`].
    pub children: Element,
}

/// Background track containing [`Indicator`].
#[component]
pub fn Track(props: TrackProps) -> Element {
    rsx! {
        div {
            "data-slot": "meter-track",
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

/// Filled bar indicator scaled to the parent [`Root`] percentage.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<MeterCtx>();
    let pct = *ctx.pct.read();
    rsx! {
        div {
            "data-slot": "meter-indicator",
            style: "width: {pct:.2}%;",
            ..props.attributes,
        }
    }
}
