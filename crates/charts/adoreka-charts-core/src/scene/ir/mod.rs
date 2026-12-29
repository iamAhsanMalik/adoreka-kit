//! Core renderer-agnostic Scene Intermediate Representation (`SceneIr`) types and draw primitives.

mod hit;
mod scene;

use std::borrow::Cow;
use std::sync::Arc;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use hit::{
    ADAPTIVE_AUTO_THRESHOLD, HitBucket, HitMode, SceneStats, SceneWarning, TooltipRow,
    should_use_canvas,
};
pub(crate) use scene::empty_scene;
pub use scene::{PeakCallout, SceneIr, TooltipAnalytics};

#[cfg(feature = "serde")]
pub(in crate::scene) mod nan_vec_serde {
    use serde::ser::SerializeSeq;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(values: &[f64], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(values.len()))?;
        for &v in values {
            if v.is_finite() {
                seq.serialize_element(&Some(v))?;
            } else {
                seq.serialize_element(&Option::<f64>::None)?;
            }
        }
        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<f64>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let opts = Vec::<Option<f64>>::deserialize(deserializer)?;
        Ok(opts.into_iter().map(|v| v.filter(|x| x.is_finite()).unwrap_or(f64::NAN)).collect())
    }
}

#[cfg(feature = "serde")]
pub(super) mod nan_f64_serde {
    use serde::{Deserialize, Deserializer, Serializer};

    // Serde's `with` contract requires `fn(&T, S)` even for `Copy` primitives like `f64`.
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub fn serialize<S>(value: &f64, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if value.is_finite() {
            serializer.serialize_some(value)
        } else {
            serializer.serialize_none()
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<f64, D::Error>
    where
        D: Deserializer<'de>,
    {
        Ok(Option::<f64>::deserialize(deserializer)?.filter(|x| x.is_finite()).unwrap_or(f64::NAN))
    }
}

#[cfg(feature = "serde")]
pub(super) mod nan_opt_f64_serde {
    use serde::{Deserialize, Deserializer, Serializer};

    // Serde's `with` contract requires `fn(&Option<T>, S)` rather than `Option<&T>`.
    #[allow(clippy::ref_option)]
    pub fn serialize<S>(value: &Option<f64>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match value.filter(|v| v.is_finite()) {
            Some(v) => serializer.serialize_some(&v),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Ok(Option::<f64>::deserialize(deserializer)?.filter(|x| x.is_finite()))
    }
}

/// Resolves CSS `var(--..., fallback)` and `currentColor` strings to concrete static colors
/// suitable for offline standalone SVG export.
pub(in crate::scene) fn resolve_standalone_color(input: &str) -> &str {
    const FALLBACK: &str = "#18181b";
    let mut cur = input.trim();
    for _ in 0..4 {
        if cur.eq_ignore_ascii_case("currentColor") {
            return FALLBACK;
        }
        if let Some(inner) = cur.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) {
            match inner.split_once(',') {
                Some((_, fallback)) => {
                    let trimmed = fallback.trim();
                    if trimmed.is_empty() {
                        return FALLBACK;
                    }
                    cur = trimmed;
                }
                None => return FALLBACK,
            }
        } else {
            return cur;
        }
    }
    if cur.starts_with("var(") || cur.eq_ignore_ascii_case("currentColor") { FALLBACK } else { cur }
}

/// Type `PlotBox`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PlotBox {
    /// Configured `x` value (x).
    pub x: f64,
    /// Configured `y` value (y).
    pub y: f64,
    /// Configured `w` value (w).
    pub w: f64,
    /// Configured `h` value (h).
    pub h: f64,
}

/// Type `LinearGradientDef`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LinearGradientDef {
    /// Configured `id` value (id).
    pub id: String,
    /// Configured `color` value (color).
    pub color: String,
    /// Configured `top_opacity` value (top opacity).
    pub top_opacity: f64,
    /// Configured `bot_opacity` value (bot opacity).
    pub bot_opacity: f64,
}

/// Enumeration `TextAlign`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum TextAlign {
    /// `Start` variant.
    Start,
    /// `Middle` variant.
    Middle,
    /// `End` variant.
    End,
}

impl TextAlign {
    /// Constant `fn`.
    pub const fn svg_anchor(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Middle => "middle",
            Self::End => "end",
        }
    }
}

/// Enumeration `TextKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum TextKind {
    /// `Axis` variant.
    Axis,
    /// `Value` variant.
    Value,
    /// `Kpi` variant.
    Kpi,
}

/// Typed semantic or literal paint for [`SceneOp`] primitives.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum Paint {
    /// Transparent / no paint (`"none"`).
    None,
    /// Standard subtle chart gridline token (`var(--dx-chart-grid, currentColor)`).
    Grid,
    /// Emphasized baseline/zero gridline token (`var(--dx-chart-grid-strong, currentColor)`).
    GridStrong,
    /// Card/chart surface cutout stroke (`var(--dx-chart-surface, #09090b)`).
    Surface,
    /// Bullish candlestick wick & body token (`var(--dx-chart-candle-up, #22c55e)`).
    CandleUp,
    /// Bearish candlestick wick & body token (`var(--dx-chart-candle-down, #f43f5e)`).
    CandleDown,
    /// Reference to a compiled [`LinearGradientDef`] by ID (`url(#id)`).
    Gradient(Arc<str>),
    /// Literal CSS color string (hex, rgb, hsl, or custom var).
    Color(Arc<str>),
}

impl Paint {
    /// Creates a shared [`Paint::Color`] without cloning when given an `Arc<str>`.
    #[inline]
    pub fn color(color: impl Into<Arc<str>>) -> Self {
        Self::Color(color.into())
    }

    /// Creates a shared [`Paint::Gradient`] without cloning when given an `Arc<str>`.
    #[inline]
    pub fn gradient(id: impl Into<Arc<str>>) -> Self {
        Self::Gradient(id.into())
    }

    /// Returns `true` if this paint represents a semantic gridline.
    pub const fn is_grid(&self) -> bool {
        matches!(self, Self::Grid | Self::GridStrong)
    }

    /// Resolves this paint to an SVG `fill` or `stroke` attribute string.
    pub fn as_svg(&self) -> Cow<'_, str> {
        match self {
            Self::None => Cow::Borrowed("none"),
            Self::Grid => Cow::Borrowed("var(--dx-chart-grid, currentColor)"),
            Self::GridStrong => Cow::Borrowed("var(--dx-chart-grid-strong, currentColor)"),
            Self::Surface => Cow::Borrowed("var(--dx-chart-surface, #09090b)"),
            Self::CandleUp => Cow::Borrowed("var(--dx-chart-candle-up, #22c55e)"),
            Self::CandleDown => Cow::Borrowed("var(--dx-chart-candle-down, #f43f5e)"),
            Self::Gradient(id) => Cow::Owned(format!("url(#{id})")),
            Self::Color(c) => Cow::Borrowed(c.as_ref()),
        }
    }

    /// Resolves this paint to a concrete SVG color string for offline standalone export,
    /// replacing CSS custom properties and `currentColor` with static fallbacks.
    pub fn as_standalone_svg(&self) -> Cow<'_, str> {
        match self {
            Self::None => Cow::Borrowed("none"),
            Self::Grid | Self::GridStrong => Cow::Borrowed("#71717a"),
            Self::Surface => Cow::Borrowed("#09090b"),
            Self::CandleUp => Cow::Borrowed("#22c55e"),
            Self::CandleDown => Cow::Borrowed("#f43f5e"),
            Self::Gradient(id) => Cow::Owned(format!("url(#{id})")),
            Self::Color(c) => Cow::Borrowed(resolve_standalone_color(c.as_ref())),
        }
    }

    /// Default stroke opacity for semantic line paints.
    pub const fn stroke_opacity(&self) -> &'static str {
        match self {
            Self::Grid => "0.14",
            Self::GridStrong => "0.26",
            _ => "1",
        }
    }
}

/// Renderer-agnostic SVG/Canvas draw primitive compiled into [`SceneIr`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum SceneOp {
    /// `Line` variant.
    Line {
        /// Public API item.
        x1: f64,
        /// Public API item.
        y1: f64,
        /// Public API item.
        x2: f64,
        /// Public API item.
        y2: f64,
        /// Public API item.
        stroke: Paint,
        /// Public API item.
        stroke_width: f64,
        /// Public API item.
        dashed: bool,
    },
    /// `Path` variant.
    Path {
        /// Public API item.
        d: String,
        /// Public API item.
        fill: Paint,
        /// Public API item.
        fill_opacity: f64,
        /// Public API item.
        stroke: Paint,
        /// Public API item.
        stroke_width: f64,
    },
    /// `Circle` variant.
    Circle {
        /// Public API item.
        cx: f64,
        /// Public API item.
        cy: f64,
        /// Public API item.
        r: f64,
        /// Public API item.
        fill: Paint,
        /// Public API item.
        fill_opacity: f64,
        /// Public API item.
        stroke: Paint,
        /// Public API item.
        stroke_width: f64,
    },
    /// `Text` variant.
    Text {
        /// Public API item.
        x: f64,
        /// Public API item.
        y: f64,
        /// Public API item.
        text: String,
        /// Public API item.
        align: TextAlign,
        /// Public API item.
        kind: TextKind,
    },
}

impl SceneOp {
    /// Returns `true` for data marks (`Path`, `Circle`, non-grid `Line`) that should be clipped
    /// to `SceneIr::plot_box` when `SceneIr::clip_marks` is active or dimmed during selection.
    #[inline]
    pub const fn is_clipped_mark(&self) -> bool {
        match self {
            Self::Path { .. } | Self::Circle { .. } => true,
            Self::Line { stroke, .. } => !stroke.is_grid(),
            Self::Text { .. } => false,
        }
    }
}
