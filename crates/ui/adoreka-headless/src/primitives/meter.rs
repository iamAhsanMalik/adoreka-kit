//! Accessible scalar meter primitives (`role="meter"`).

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{merge_attributes, use_unique_id};

#[derive(Clone, Copy)]
struct MeterCtx {
    pct: Memo<f64>,
    label_id: Signal<String>,
    label_count: Signal<usize>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Current scalar value.
    pub value: ReadSignal<f64>,
    /// Minimum bound (defaults to `0.0`).
    #[props(default)]
    pub min: Option<f64>,
    /// Maximum bound (defaults to `100.0`).
    #[props(default)]
    pub max: Option<f64>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Label`], [`Value`], [`Track`], and [`Indicator`] elements.
    pub children: Element,
}

fn compute_meter_metrics(raw_min: f64, raw_max: f64, raw_val: f64) -> (f64, f64, f64, f64) {
    let min = if raw_min.is_finite() { raw_min } else { 0.0 };
    let max = if raw_max.is_finite() && raw_max > min {
        raw_max
    } else {
        let fallback = min + 100.0;
        if fallback.is_finite() && fallback > min { fallback } else { min }
    };
    let value = if raw_val.is_finite() { raw_val.clamp(min, max) } else { min };
    let span = max - min;
    let raw_pct = if span.is_finite() && span > 0.0 {
        ((value - min) / span) * 100.0
    } else {
        let half_span = max * 0.5 - min * 0.5;
        if half_span.is_finite() && half_span > 0.0 {
            ((value * 0.5 - min * 0.5) / half_span) * 100.0
        } else {
            0.0
        }
    };
    let pct = if raw_pct.is_finite() { raw_pct.clamp(0.0, 100.0) } else { 0.0 };
    (min, max, value, pct)
}

/// Container exposing WAI-ARIA `role="meter"` semantics.
#[component]
pub fn Root(props: RootProps) -> Element {
    let min_prop = props.min.unwrap_or(0.0);
    let max_prop = props.max.unwrap_or(100.0);
    let mut min_sig = use_signal(|| min_prop);
    let mut max_sig = use_signal(|| max_prop);
    use_effect(use_reactive!(|(min_prop, max_prop)| {
        if min_sig.peek().to_bits() != min_prop.to_bits() {
            min_sig.set(min_prop);
        }
        if max_sig.peek().to_bits() != max_prop.to_bits() {
            max_sig.set(max_prop);
        }
    }));
    let metrics =
        use_memo(move || compute_meter_metrics(*min_sig.read(), *max_sig.read(), (props.value)()));
    let pct = use_memo(move || metrics().3);
    let label_id = use_unique_id();
    let label_count = use_signal(|| 0usize);

    use_context_provider(|| MeterCtx { pct, label_id, label_count });

    let (min, max, value, _) = metrics();
    let mut base_attrs = vec![
        Attribute::new("role", "meter", None, false),
        Attribute::new("aria-valuemin", format!("{min}"), None, false),
        Attribute::new("aria-valuemax", format!("{max}"), None, false),
        Attribute::new("aria-valuenow", format!("{value}"), None, false),
    ];
    if *label_count.read() > 0 {
        base_attrs.push(Attribute::new("aria-labelledby", label_id.read().clone(), None, false));
    }
    let merged = merge_attributes(vec![base_attrs, props.attributes]);

    rsx! {
        div {
            "data-slot": "meter",
            ..merged,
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
    let mut ctx = use_context::<MeterCtx>();
    use_sync_explicit_id(ctx.label_id, &props.attributes);
    let mut registered = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        if !*registered.peek() {
            registered.set(true);
            let next = ctx.label_count.peek().saturating_add(1);
            ctx.label_count.set(next);
        }
    });
    use_drop(move || {
        if registered.try_peek().is_ok_and(|v| *v)
            && let Ok(mut reg) = registered.try_write()
        {
            *reg = false;
            if let Ok(mut count) = ctx.label_count.try_write() {
                *count = count.saturating_sub(1);
            }
        }
    });
    let lid = ctx.label_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", lid, None, false)], props.attributes]);
    rsx! {
        span {
            "data-slot": "meter-label",
            ..merged,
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
    let pct = (ctx.pct)();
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
    let pct = (ctx.pct)();
    let merged = merge_attributes(vec![
        vec![Attribute::new("style", format!("width: {pct:.2}%;"), None, false)],
        props.attributes,
    ]);
    rsx! {
        div {
            "data-slot": "meter-indicator",
            ..merged,
        }
    }
}
