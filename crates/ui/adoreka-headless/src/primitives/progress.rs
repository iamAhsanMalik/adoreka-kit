//! Accessible progress bar primitives (`role="progressbar"`).

use dioxus::prelude::*;

use crate::core::merge_attributes;

#[derive(Clone, Copy)]
struct ProgressCtx {
    value: Memo<Option<f64>>,
    max: Memo<f64>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Current progress value (`None` renders indeterminate mode).
    #[props(default)]
    pub value: ReadSignal<Option<f64>>,
    /// Maximum value (`> 0.0`).
    #[props(default = ReadSignal::new(Signal::new(100.0)))]
    pub max: ReadSignal<f64>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Indicator`] element.
    pub children: Element,
}

/// Progress bar container exposing `role="progressbar"` and `aria-value*` attributes.
#[component]
pub fn Root(props: RootProps) -> Element {
    let max_memo = use_memo(move || {
        let raw = (props.max)();
        if raw.is_finite() && raw > 0.0 { raw } else { 100.0 }
    });
    let val_memo = use_memo(move || {
        let max = max_memo();
        (props.value)().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, max))
    });
    use_context_provider(|| ProgressCtx { value: val_memo, max: max_memo });

    let max = max_memo();
    let val = val_memo();
    let pct = val.map(|v| (v / max) * 100.0);
    let state = match val {
        None => "indeterminate",
        Some(v) if (v - max).abs() <= f64::EPSILON => "complete",
        Some(_) => "loading",
    };
    let mut base_attrs = Vec::new();
    if let Some(p) = pct {
        base_attrs.push(Attribute::new(
            "style",
            format!("--progress-value: {p:.2}%;"),
            None,
            false,
        ));
    }
    let merged = merge_attributes(vec![base_attrs, props.attributes]);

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
            ..merged,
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
    /// Optional indicator content.
    #[props(default)]
    pub children: Element,
}

/// Progress fill indicator reflecting the parent [`Root`] completion percentage.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<ProgressCtx>();
    let val = (ctx.value)();
    let max = (ctx.max)();
    let pct = val.map(|v| (v / max) * 100.0);
    let state = match val {
        None => "indeterminate",
        Some(v) if (v - max).abs() <= f64::EPSILON => "complete",
        Some(_) => "loading",
    };
    let mut base_attrs = Vec::new();
    if let Some(p) = pct {
        base_attrs.push(Attribute::new("style", format!("width: {p:.2}%;"), None, false));
    }
    let merged = merge_attributes(vec![base_attrs, props.attributes]);

    rsx! {
        div {
            "data-slot": "progress-indicator",
            "data-state": state,
            ..merged,
            {props.children}
        }
    }
}
