//! Pure-Rust range math helpers for chart brush zoom and horizontal panning.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashSet};

use adoreka_charts_core::{CategoricalSeries, ChartSeries, NumericSeries};

/// Computes the pre-downsampled raw dataset length across visible series, returning the
/// unique-label count when `join_by_label` is active across multiple visible series.
/// Uses zero `String` allocations on the common all-finite-`x` and no-`x` fast paths.
pub(crate) fn raw_visible_len_numeric(
    list: &[NumericSeries],
    hidden: &BTreeSet<String>,
    join_by_label: bool,
) -> usize {
    let visible: Vec<&NumericSeries> = list.iter().filter(|s| !hidden.contains(s.name())).collect();
    if visible.is_empty() {
        return 0;
    }
    if !join_by_label || visible.len() == 1 || visible.iter().all(|s| s.x().is_none()) {
        return visible.iter().map(|s| s.len()).max().unwrap_or(0);
    }
    let all_finite_x = visible.iter().all(|s| {
        s.x()
            .is_some_and(|xs| xs.len() >= s.len() && xs.iter().take(s.len()).all(|v| v.is_finite()))
    });
    if all_finite_x {
        let mut seen_bits = HashSet::<u64>::new();
        for s in visible {
            if let Some(xs) = s.x() {
                for &raw_x in xs.iter().take(s.len()) {
                    let x = if raw_x == 0.0 { 0.0 } else { raw_x };
                    seen_bits.insert(x.to_bits());
                }
            }
        }
        return seen_bits.len();
    }
    let mut seen = HashSet::<Cow<'_, str>>::new();
    for s in visible {
        match s.x() {
            Some(xs) => {
                for &v in xs.iter().take(s.len()) {
                    seen.insert(Cow::Owned(v.to_string()));
                }
                for i in xs.len()..s.len() {
                    seen.insert(Cow::Owned((i + 1).to_string()));
                }
            }
            None => {
                for i in 0..s.len() {
                    seen.insert(Cow::Owned(i.to_string()));
                }
            }
        }
    }
    seen.len()
}

/// Computes the pre-downsampled raw dataset length across visible categorical series.
pub(crate) fn raw_visible_len_categorical(
    list: &[CategoricalSeries],
    hidden: &BTreeSet<String>,
    join_by_label: bool,
) -> usize {
    let visible: Vec<&CategoricalSeries> =
        list.iter().filter(|s| !hidden.contains(s.name())).collect();
    if visible.is_empty() {
        return 0;
    }
    if !join_by_label || visible.len() == 1 {
        return visible.iter().map(|s| s.len()).max().unwrap_or(0);
    }
    let mut seen = HashSet::<Cow<'_, str>>::new();
    for s in visible {
        let labels = s.labels();
        for i in 0..s.len() {
            let lbl = labels
                .get(i)
                .map_or_else(|| Cow::Owned((i + 1).to_string()), |l| Cow::Borrowed(l.as_ref()));
            seen.insert(lbl);
        }
    }
    seen.len()
}

/// Computes the pre-downsampled raw dataset length across visible [`ChartSeries`].
pub(crate) fn raw_visible_len_series(
    list: &[ChartSeries],
    hidden: &BTreeSet<String>,
    join_by_label: bool,
) -> usize {
    let visible: Vec<&ChartSeries> = list.iter().filter(|s| !hidden.contains(&s.name)).collect();
    if visible.is_empty() {
        return 0;
    }
    if !join_by_label || visible.len() == 1 {
        return visible.iter().map(|s| s.points.len()).max().unwrap_or(0);
    }
    let mut seen = HashSet::<&str>::new();
    for s in visible {
        for p in &s.points {
            seen.insert(p.label.as_str());
        }
    }
    seen.len()
}

/// Computes the next inclusive brush range when zooming in or out around `anchor_ratio`
/// in `[0.0, 1.0]`. Returns `None` when zooming out reaches the full dataset (`0..=total-1`).
pub(super) fn compute_zoom_range(
    current: Option<(usize, usize)>,
    total: usize,
    anchor_ratio: f64,
    zoom_in: bool,
) -> Option<(usize, usize)> {
    compute_zoom_range_factor(current, total, anchor_ratio, if zoom_in { 0.8 } else { 1.25 })
}

/// Computes the next inclusive brush range using a continuous multiplicative `factor`
/// (`< 1.0` zooms in, `> 1.0` zooms out). Returns `None` when reaching the full dataset.
pub(super) fn compute_zoom_range_factor(
    current: Option<(usize, usize)>,
    total: usize,
    anchor_ratio: f64,
    factor: f64,
) -> Option<(usize, usize)> {
    if total < 4 || !factor.is_finite() || factor <= 0.0 {
        return current;
    }
    let clamped_factor = factor.clamp(0.1, 10.0);
    let max_idx = total - 1;
    let (lo, hi) = current.map_or((0, max_idx), |(l, h)| (l.min(max_idx), h.min(max_idx)));
    let span = hi.saturating_sub(lo).max(2);
    let next_span = ((span as f64) * clamped_factor).round() as usize;
    let target_span = next_span.clamp(2, max_idx);
    if target_span >= max_idx {
        return None;
    }
    let ratio = if anchor_ratio.is_finite() { anchor_ratio.clamp(0.0, 1.0) } else { 0.5 };
    let anchor = lo + ((span as f64) * ratio).round() as usize;
    let left_len = ((target_span as f64) * ratio).round() as usize;
    let mut new_lo = anchor.saturating_sub(left_len);
    let mut new_hi = new_lo.saturating_add(target_span);
    if new_hi > max_idx {
        new_hi = max_idx;
        new_lo = max_idx.saturating_sub(target_span);
    }
    Some((new_lo, new_hi))
}

/// Shifts an inclusive `(lo, hi)` brush window by `delta_buckets` while preserving its span
/// and clamping within `0..=total-1`.
pub(super) fn compute_pan_range(
    current: (usize, usize),
    total: usize,
    delta_buckets: isize,
) -> (usize, usize) {
    if total < 2 {
        return current;
    }
    let max_idx = total - 1;
    let lo = current.0.min(max_idx);
    let hi = current.1.min(max_idx);
    let span = hi.saturating_sub(lo);
    let max_lo = max_idx.saturating_sub(span);
    let new_lo = lo.saturating_add_signed(delta_buckets).min(max_lo);
    (new_lo, new_lo + span)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_in_and_out_around_center_and_edges() {
        let zoomed = compute_zoom_range(None, 100, 0.5, true).expect("should zoom in");
        assert!(zoomed.1 - zoomed.0 < 99);
        assert!(zoomed.0 > 0 && zoomed.1 < 99);

        let full = compute_zoom_range(Some((5, 95)), 100, 0.5, false);
        assert_eq!(full, None);

        let left_edge = compute_zoom_range(None, 50, 0.0, true).expect("should zoom left");
        assert_eq!(left_edge.0, 0);

        let right_edge = compute_zoom_range(None, 50, 1.0, true).expect("should zoom right");
        assert_eq!(right_edge.1, 49);
    }

    #[test]
    fn pan_preserves_span_and_clamps() {
        assert_eq!(compute_pan_range((10, 30), 100, 5), (15, 35));
        assert_eq!(compute_pan_range((10, 30), 100, -50), (0, 20));
        assert_eq!(compute_pan_range((80, 99), 100, 25), (80, 99));
    }

    #[test]
    fn raw_visible_len_numeric_dedups_finite_x_and_normalizes_neg_zero() {
        let s1 = NumericSeries::try_with_x("A", vec![-0.0, 1.0, 2.0], vec![1.0, 2.0, 3.0])
            .expect("valid s1");
        let s2 = NumericSeries::try_with_x("B", vec![0.0, 2.0, 3.0], vec![4.0, 5.0, 6.0])
            .expect("valid s2");
        let hidden = BTreeSet::new();
        assert_eq!(raw_visible_len_numeric(&[s1, s2], &hidden, true), 4);

        let no_x1 = NumericSeries::new("A", vec![1.0, 2.0, 3.0]);
        let no_x2 = NumericSeries::new("B", vec![1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(raw_visible_len_numeric(&[no_x1, no_x2], &hidden, true), 5);

        let mixed1 =
            NumericSeries::try_with_x("A", vec![0.0, 1.0], vec![1.0, 2.0]).expect("valid mixed1");
        let mixed2 = NumericSeries::new("B", vec![3.0, 4.0, 5.0]);
        assert_eq!(raw_visible_len_numeric(&[mixed1, mixed2], &hidden, true), 3);
    }

    #[test]
    fn zoom_factor_scales_proportionally_and_guards_invalid_values() {
        let gentle = compute_zoom_range_factor(None, 200, 0.5, 0.95).expect("gentle zoom");
        let strong = compute_zoom_range_factor(None, 200, 0.5, 0.6).expect("strong zoom");
        assert!(strong.1 - strong.0 < gentle.1 - gentle.0);
        assert_eq!(compute_zoom_range_factor(Some((10, 50)), 200, 0.5, f64::NAN), Some((10, 50)));
        assert_eq!(compute_zoom_range_factor(Some((10, 50)), 200, 0.5, -1.0), Some((10, 50)));
    }
}
