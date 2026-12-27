//! Waterfall bridge step computation.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Semantic classification of a single bar in a [`ChartKind::Waterfall`](crate::data::ChartKind::Waterfall) chart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum WaterfallStepKind {
    /// Positive delta stepping upward from `start` to `end`.
    Increase,
    /// Negative delta stepping downward from `start` to `end`.
    Decrease,
    /// Subtotal or final total bar anchored at `0.0` up/down to the running cumulative total.
    Total,
}

/// Computed geometry interval for one Waterfall bar.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct WaterfallStep {
    /// Baseline value where the bar begins (`0.0` for [`WaterfallStepKind::Total`]).
    pub start: f64,
    /// Ending cumulative value after this bar (`NaN` if the input delta was non-finite and not a total).
    pub end: f64,
    /// Signed delta contributed by this step (equals `end` for [`WaterfallStepKind::Total`]).
    pub delta: f64,
    /// Classification used for semantic coloring and tooltips.
    pub kind: WaterfallStepKind,
}

/// Computes cumulative [`WaterfallStep`] intervals from a sequence of signed deltas and optional
/// subtotal/total indices.
///
/// - Normal indices step from `running` to `running + v` (skipping non-finite deltas without
///   corrupting `running`).
/// - Indices present in `total_indices` render anchored from `0.0` to the current cumulative
///   `running` total without altering `running`, supporting both intermediate subtotals and
///   final totals (e.g. Gross Profit and Net Result in a P&L bridge).
#[must_use]
pub fn compute_waterfall_steps(
    values: &[f64],
    total_indices: &std::collections::BTreeSet<usize>,
) -> Vec<WaterfallStep> {
    let mut steps = Vec::with_capacity(values.len());
    let mut running = 0.0_f64;

    for (i, &v) in values.iter().enumerate() {
        if total_indices.contains(&i) {
            steps.push(WaterfallStep {
                start: 0.0,
                end: running,
                delta: running,
                kind: WaterfallStepKind::Total,
            });
            continue;
        }
        if !v.is_finite() {
            steps.push(WaterfallStep {
                start: running,
                end: f64::NAN,
                delta: f64::NAN,
                kind: WaterfallStepKind::Increase,
            });
            continue;
        }
        let start = running;
        let next = running + v;
        let end = if next.is_finite() { next } else { running };
        running = end;
        steps.push(WaterfallStep {
            start,
            end,
            delta: v,
            kind: if v >= 0.0 { WaterfallStepKind::Increase } else { WaterfallStepKind::Decrease },
        });
    }
    steps
}
