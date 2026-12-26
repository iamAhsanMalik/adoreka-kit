//! Accessible progress bar primitives (`role="progressbar"`).

use dioxus::prelude::*;

#[derive(Clone, Copy)]
struct ProgressCtx {
    value: Option<f64>,
    max: f64,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Current progress value (`None` renders indeterminate mode).
    #[props(default)]
    pub value: Option<f64>,
    /// Maximum value (`> 0.0`).
    #[props(default = 100.0)]
    pub max: f64,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Indicator`] element.
    pub children: Element,
}

/// Progress bar container exposing `role="progressbar"` and `aria-value*` attributes.
#[component]
pub fn Root(props: RootProps) -> Element {
    let max = if props.max.is_finite() && props.max > 0.0 { props.max } else { 100.0 };
    let val = props.value.filter(|v| v.is_finite()).map(|v| v.clamp(0.0, max));
    let state = match val {
        None => "indeterminate",
        Some(v) if (v - max).abs() <= f64::EPSILON => "complete",
        Some(_) => "loading",
    };

    use_context_provider(|| ProgressCtx { value: val, max });

    rsx! {
        div {
            role: "progressbar",
            "data-slot": "progress",
            "data-state": state,
            "data-value": val.map(|v| format!("{v}")),
            "data-max": "{max}",
            aria_valuemin: "0",
            aria_valuemax: "{max}",
            aria_valuenow: val.map(|v| format!("{v}")),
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

/// Progress fill indicator reflecting the parent [`Root`] completion percentage.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<ProgressCtx>();
    let pct = ctx.value.map(|v| (v / ctx.max) * 100.0);
    let state = match ctx.value {
        None => "indeterminate",
        Some(v) if (v - ctx.max).abs() <= f64::EPSILON => "complete",
        Some(_) => "loading",
    };

    rsx! {
        div {
            "data-slot": "progress-indicator",
            "data-state": state,
            style: pct.map(|p| format!("width: {p:.2}%;")),
            ..props.attributes,
        }
    }
}
