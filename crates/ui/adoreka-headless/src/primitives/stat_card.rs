//! Headless KPI stat-card primitive with optional pure-Rust SVG sparkline.

use dioxus::prelude::*;

/// Direction token emitted via `data-trend` on [`StatCard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatTrend {
    /// Flat or unspecified trend.
    #[default]
    Neutral,
    /// Positive upward trend.
    Up,
    /// Negative downward trend.
    Down,
}

impl StatTrend {
    /// Returns the canonical lowercase trend token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

/// Projects numeric series values into an inline SVG `<polyline points="...">` string.
#[must_use]
pub fn sparkline_polyline_points(values: &[f64], width: f64, height: f64) -> String {
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return String::new();
    }
    let finite: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if finite.len() < 2 {
        return String::new();
    }
    let min_val = finite.iter().copied().fold(f64::INFINITY, f64::min);
    let max_val = finite.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let raw_span = max_val - min_val;
    let (use_half, span) = if raw_span.is_finite() {
        (false, raw_span)
    } else {
        (true, max_val * 0.5 - min_val * 0.5)
    };
    let has_span = span.is_finite() && span > 0.0;
    let denom = f64::from(u32::try_from(finite.len().saturating_sub(1)).unwrap_or(u32::MAX));
    let pad = if height > 4.0 { 2.0 } else { 0.0 };
    let usable_h = (height - pad * 2.0).max(0.0);

    finite
        .iter()
        .enumerate()
        .filter_map(|(idx, &val)| {
            let x = (f64::from(u32::try_from(idx).unwrap_or(u32::MAX)) / denom) * width;
            let norm = if !has_span {
                0.5
            } else if use_half {
                ((val * 0.5) - (min_val * 0.5)) / span
            } else {
                (val - min_val) / span
            };
            let y = height - pad - norm * usable_h;
            (x.is_finite() && y.is_finite()).then(|| format!("{x:.1},{y:.1}"))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Semantic KPI card displaying a metric label, primary value, delta, and optional sparkline.
#[component]
pub fn StatCard(
    /// Metric label or title.
    label: String,
    /// Primary formatted metric value.
    value: String,
    /// Optional change indicator (for example `"+12.4%"`).
    #[props(default)]
    delta: Option<String>,
    /// Semantic direction of `delta`.
    #[props(default)]
    trend: StatTrend,
    /// Optional supporting subtitle or period caption.
    #[props(default)]
    subtitle: Option<String>,
    /// Optional decorative icon element.
    #[props(default)]
    icon: Option<Element>,
    /// Optional numeric series rendered as a decorative inline SVG sparkline.
    #[props(default)]
    sparkline: Option<Vec<f64>>,
    /// Additional attributes forwarded to the `<article>` element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let points = sparkline.as_deref().map(|vals| sparkline_polyline_points(vals, 96.0, 28.0));

    rsx! {
        article {
            "data-slot": "stat-card",
            "data-trend": trend.as_str(),
            ..attributes,
            div {
                "data-slot": "stat-card-header",
                span { "data-slot": "stat-card-label", {label} }
                if let Some(icon_node) = icon {
                    span { "data-slot": "stat-card-icon", aria_hidden: "true", {icon_node} }
                }
            }
            div {
                "data-slot": "stat-card-body",
                span { "data-slot": "stat-card-value", {value} }
                if let Some(delta_text) = delta {
                    span {
                        "data-slot": "stat-card-delta",
                        "data-trend": trend.as_str(),
                        {delta_text}
                    }
                }
            }
            if let Some(pts) = points
                && !pts.is_empty()
            {
                svg {
                    "data-slot": "stat-card-sparkline",
                    "aria-hidden": "true",
                    width: "96",
                    height: "28",
                    view_box: "0 0 96 28",
                    polyline {
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "1.5",
                        points: pts,
                    }
                }
            }
            if let Some(sub) = subtitle {
                p { "data-slot": "stat-card-subtitle", {sub} }
            }
        }
    }
}
