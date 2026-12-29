//! Shared choropleth, callout, and label styling helpers so SVG, `Canvas2D`, and `Legend`
//! stay visually aligned across all built-in map themes and value distributions.

use adoreka_charts_core::world_map::{ChoroplethScale, MapTheme};

pub(crate) const CHOROPLETH_FILL_VAR: &str =
    "var(--kit-accent, var(--dx-accent, var(--chart-accent, #6366f1)))";
pub(crate) const CHOROPLETH_NEGATIVE_VAR: &str =
    "var(--kit-danger, var(--dx-map-negative, #ef4444))";
pub(crate) const CHOROPLETH_MIN_INTENSITY: f64 = 0.12;
pub(crate) const CHOROPLETH_BASE_OPACITY: f64 = 0.36;
pub(crate) const CHOROPLETH_OPACITY_SPAN: f64 = 0.60;
pub(crate) const CHOROPLETH_NEGATIVE_OPACITY: f64 = 0.42;

pub(crate) const CALLOUT_BG_VAR: &str =
    "var(--kit-surface-elevated, var(--dx-chart-callout-bg, var(--dx-chart-surface, #ffffff)))";
pub(crate) const CALLOUT_FG_VAR: &str =
    "var(--kit-text, var(--dx-chart-callout-fg, var(--chart-text, #09090b)))";

/// Visual fill classification for a country polygon based on its optional choropleth datum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum CountryFillKind {
    /// Positive finite value mapped to the sequential accent scale.
    Positive { intensity: f64 },
    /// Negative finite value rendered with the diverging negative color.
    Negative,
    /// Exact zero value rendered neutrally rather than tinted as positive data.
    Zero,
    /// Missing or non-finite value rendered with the base map theme fill.
    Base,
}

impl CountryFillKind {
    pub(crate) const fn state_attr(self) -> &'static str {
        match self {
            Self::Positive { .. } => "positive",
            Self::Negative => "negative",
            Self::Zero => "zero",
            Self::Base => "none",
        }
    }
}

/// Classifies a country's choropleth datum into positive, negative, zero, or base land styling.
#[inline]
pub(crate) fn country_fill_kind(value: Option<f64>, intensity: f64) -> CountryFillKind {
    match value {
        Some(v) if v.is_finite() && v > 0.0 => {
            CountryFillKind::Positive { intensity: intensity.clamp(CHOROPLETH_MIN_INTENSITY, 1.0) }
        }
        Some(v) if v.is_finite() && v < 0.0 => CountryFillKind::Negative,
        Some(v) if v.is_finite() => CountryFillKind::Zero,
        _ => CountryFillKind::Base,
    }
}

/// Converts a normalized positive choropleth intensity in `[0.0, 1.0]` to fill opacity.
#[inline]
pub(crate) fn choropleth_opacity(intensity: f64) -> f64 {
    CHOROPLETH_BASE_OPACITY + intensity.clamp(0.0, 1.0) * CHOROPLETH_OPACITY_SPAN
}

/// Computes the exact legend swatch intensity matching `compute_choropleth_scale` in core.
#[inline]
pub(crate) fn choropleth_break_intensity(
    scale: ChoroplethScale,
    val: f64,
    idx: usize,
    breaks: &[f64],
) -> f64 {
    let count = breaks.len();
    if count <= 1 {
        return 1.0;
    }
    if scale == ChoroplethScale::Diverging {
        let max_abs = breaks.iter().copied().fold(0.0_f64, |acc, v| acc.max(v.abs()));
        if max_abs.is_finite() && max_abs > 0.0 && val.is_finite() && val != 0.0 {
            (val.abs() / max_abs).clamp(CHOROPLETH_MIN_INTENSITY, 1.0)
        } else {
            0.0
        }
    } else if scale == ChoroplethScale::Linear {
        let max_pos = breaks.last().copied().unwrap_or(0.0);
        if max_pos.is_finite() && max_pos > 0.0 && val.is_finite() && val > 0.0 {
            (val / max_pos).clamp(CHOROPLETH_MIN_INTENSITY, 1.0)
        } else {
            CHOROPLETH_MIN_INTENSITY
        }
    } else {
        let t = idx as f64 / (count - 1) as f64;
        CHOROPLETH_MIN_INTENSITY + t * (1.0 - CHOROPLETH_MIN_INTENSITY)
    }
}

/// Returns `font_size_px_str` matching core's 0-based label tiers (`0 = major`, `1 = medium`, `2 = small`).
#[inline]
pub(crate) const fn country_label_font_size(tier: u8) -> &'static str {
    match tier {
        0 => "10.0",
        1 => "9.0",
        _ => "8.2",
    }
}

/// Returns `(foreground, halo)` CSS color strings for on-map country labels under `theme`.
#[inline]
pub(crate) const fn country_label_colors(theme: MapTheme) -> (&'static str, &'static str) {
    match theme {
        MapTheme::AppleLight | MapTheme::Atlas => (
            "var(--kit-map-label-fg, var(--dx-map-label-fg, #0f172a))",
            "var(--kit-map-label-halo, var(--dx-map-label-halo, rgba(255,255,255,0.88)))",
        ),
        MapTheme::AppleDark | MapTheme::Political => (
            "var(--kit-map-label-fg, var(--dx-map-label-fg, #f8fafc))",
            "var(--kit-map-label-halo, var(--dx-map-label-halo, rgba(15,23,42,0.86)))",
        ),
        MapTheme::Monochrome | _ => (
            "var(--kit-map-label-fg, var(--dx-map-label-fg, currentColor))",
            "var(--kit-map-label-halo, var(--dx-map-label-halo, var(--kit-map-ocean, var(--dx-map-ocean, #0b1220))))",
        ),
    }
}
