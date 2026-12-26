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
    if values.len() < 2 || width <= 0.0 || height <= 0.0 {
        return String::new();
    }
    let min_val = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max_val = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = (max_val - min_val).max(1e-9);
    // Count fits comfortably in f64 for any UI sparkline series.
    #[allow(clippy::cast_precision_loss)]
    let denom = (values.len() - 1) as f64;
    let pad = 2.0;
    let usable_h = (height - pad * 2.0).max(1.0);

    values
        .iter()
        .enumerate()
        .map(|(idx, &val)| {
            // Index fits comfortably in f64 for any UI sparkline series.
            #[allow(clippy::cast_precision_loss)]
            let x = (idx as f64 / denom) * width;
            let norm = (val - min_val) / span;
            let y = height - pad - norm * usable_h;
            format!("{x:.1},{y:.1}")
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
