//! Dense flat-matrix label join and per-side Y-axis min/max bounds for Cartesian scenes.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::data::YAxisSide;

use super::super::super::{
    JoinDuplicatePolicy, SceneConfig, SceneWarning, SeriesSource, VisibleSeries,
};

/// Returns `true` when `[lo, hi]` has zero or sub-ULP relative span (safe against `±1e308`
/// overflow and never collapses scientific `<1e-12` ranges).
#[inline]
pub(super) fn is_flat_span(lo: f64, hi: f64) -> bool {
    let scale_ref = lo.abs().max(hi.abs());
    if scale_ref == 0.0 {
        return true;
    }
    let diff = hi - lo;
    diff.is_finite() && diff.abs() <= f64::EPSILON * scale_ref * 4.0
}

#[inline]
fn accumulate_duplicate(
    matrix: &mut [f64],
    finite_counts: &mut [u32],
    cell: usize,
    v: f64,
    policy: JoinDuplicatePolicy,
) {
    match policy {
        JoinDuplicatePolicy::Last => {
            matrix[cell] = v;
        }
        JoinDuplicatePolicy::First => {}
        JoinDuplicatePolicy::Sum | JoinDuplicatePolicy::Mean => {
            if !v.is_finite() {
                return;
            }
            if !matrix[cell].is_finite() {
                matrix[cell] = v;
                if !finite_counts.is_empty() {
                    finite_counts[cell] = 1;
                }
                return;
            }
            if finite_counts.is_empty() {
                let next = matrix[cell] + v;
                matrix[cell] = if next.is_finite() {
                    next
                } else if v >= 0.0 {
                    f64::MAX
                } else {
                    -f64::MAX
                };
            } else {
                let cnt = finite_counts[cell] + 1;
                finite_counts[cell] = cnt;
                let step = (v - matrix[cell]) / f64::from(cnt);
                if step.is_finite() {
                    matrix[cell] += step;
                } else {
                    matrix[cell] =
                        matrix[cell] * (f64::from(cnt - 1) / f64::from(cnt)) + v / f64::from(cnt);
                }
            }
        }
    }
}

/// Result of label-join or multi-series numeric-X alignment.
pub(super) struct JoinedSeries {
    pub labels: Vec<String>,
    pub matrix: Vec<f64>,
    pub stride: usize,
    pub aligned_x: Option<Vec<f64>>,
    pub warnings: Vec<SceneWarning>,
}

/// Aligns multi-series `NumericSeries` carrying finite explicit `x` slices by exact `f64` X
/// value (skipping allocation when `!join_by_label` and all X slices match), or runs
/// `build_label_join` when `join_by_label` is enabled.
pub(super) fn prepare_series_join(
    visible: &[VisibleSeries<'_>],
    cfg: &SceneConfig,
) -> JoinedSeries {
    let all_numeric_with_x = visible.len() > 1
        && visible.iter().all(|s| matches!(s.source, SeriesSource::Numeric(n) if n.x().is_some()));
    if all_numeric_with_x {
        let all_finite = visible.iter().all(|s| match s.source {
            SeriesSource::Numeric(n) => n.x().is_some_and(|xs| xs.iter().all(|v| v.is_finite())),
            _ => false,
        });
        if all_finite {
            let first_x = match visible[0].source {
                SeriesSource::Numeric(n) => n.x(),
                _ => None,
            };
            let all_equal = !cfg.join_by_label
                && first_x.is_some_and(|fx| {
                    visible[1..].iter().all(|s| match s.source {
                        SeriesSource::Numeric(n) => n.x() == Some(fx),
                        _ => false,
                    })
                });
            if !all_equal {
                let (labels, matrix, stride, xs, warnings) =
                    build_numeric_x_join(visible, cfg.join_duplicate_policy);
                return JoinedSeries { labels, matrix, stride, aligned_x: Some(xs), warnings };
            }
            return JoinedSeries {
                labels: Vec::new(),
                matrix: Vec::new(),
                stride: 0,
                aligned_x: None,
                warnings: Vec::new(),
            };
        }
    }
    if cfg.join_by_label && visible.len() > 1 {
        let (labels, matrix, stride, warnings) =
            build_label_join(visible, cfg.join_duplicate_policy);
        JoinedSeries { labels, matrix, stride, aligned_x: None, warnings }
    } else {
        JoinedSeries {
            labels: Vec::new(),
            matrix: Vec::new(),
            stride: 0,
            aligned_x: None,
            warnings: Vec::new(),
        }
    }
}

/// Aligns multiple `NumericSeries` with finite explicit `x` slices by exact `f64` X value
/// (sorted ascending, normalizing `-0.0` to `0.0`) so series `1..N` never lose their X column.
fn build_numeric_x_join(
    visible: &[VisibleSeries<'_>],
    policy: JoinDuplicatePolicy,
) -> (Vec<String>, Vec<f64>, usize, Vec<f64>, Vec<SceneWarning>) {
    let mut xs = Vec::new();
    let mut seen_bits = HashSet::<u64>::new();
    for s in visible {
        if let SeriesSource::Numeric(nref) = s.source
            && let Some(s_xs) = nref.x()
        {
            for &raw_x in s_xs {
                let x = if raw_x == 0.0 { 0.0 } else { raw_x };
                if x.is_finite() && seen_bits.insert(x.to_bits()) {
                    xs.push(x);
                }
            }
        }
    }
    xs.sort_unstable_by(f64::total_cmp);
    let stride = xs.len();
    let index_by_bits: HashMap<u64, usize> =
        xs.iter().enumerate().map(|(i, &x)| (x.to_bits(), i)).collect();
    let labels: Vec<String> = xs.iter().map(f64::to_string).collect();
    let total_cells = visible.len() * stride;
    let mut matrix = vec![f64::NAN; total_cells];
    let mut seen_counts = vec![0u32; total_cells];
    let mut finite_counts = if matches!(policy, JoinDuplicatePolicy::Mean) {
        vec![0u32; total_cells]
    } else {
        Vec::new()
    };
    let mut warnings = Vec::new();

    for (si, s) in visible.iter().enumerate() {
        let row_offset = si * stride;
        if let SeriesSource::Numeric(nref) = s.source
            && let Some(s_xs) = nref.x()
        {
            for (i, &raw_x) in s_xs.iter().enumerate() {
                let x = if raw_x == 0.0 { 0.0 } else { raw_x };
                if let Some(&col) = index_by_bits.get(&x.to_bits()) {
                    let cell = row_offset + col;
                    let v = s.source.value_at(i);
                    let count = seen_counts[cell] + 1;
                    seen_counts[cell] = count;
                    if count == 1 {
                        matrix[cell] = v;
                        if !finite_counts.is_empty() && v.is_finite() {
                            finite_counts[cell] = 1;
                        }
                    } else {
                        accumulate_duplicate(&mut matrix, &mut finite_counts, cell, v, policy);
                    }
                }
            }
        }
        for (col, label) in labels.iter().enumerate() {
            let cell = row_offset + col;
            if seen_counts[cell] > 1 {
                warnings.push(SceneWarning::DuplicateJoinedLabel {
                    series_name: Arc::clone(&s.name),
                    label: label.clone(),
                    occurrences: seen_counts[cell] as usize,
                });
            }
        }
    }
    (labels, matrix, stride, xs, warnings)
}

/// Aligns multiple series by label into a dense row-major `Vec<f64>` matrix (`NaN` for missing),
/// resolving duplicate labels per series according to `policy` and emitting
/// [`SceneWarning::DuplicateJoinedLabel`] diagnostics when collisions occur.
pub(super) fn build_label_join(
    visible: &[VisibleSeries<'_>],
    policy: JoinDuplicatePolicy,
) -> (Vec<String>, Vec<f64>, usize, Vec<SceneWarning>) {
    let mut labels = Vec::new();
    let mut index_by_label = HashMap::<String, usize>::new();
    for s in visible {
        let len = s.source.len();
        for i in 0..len {
            let lbl = s.source.label_str(i);
            if !index_by_label.contains_key(lbl.as_ref()) {
                let owned = lbl.into_owned();
                let col = labels.len();
                labels.push(owned.clone());
                index_by_label.insert(owned, col);
            }
        }
    }
    let stride = labels.len();
    let total_cells = visible.len() * stride;
    let mut matrix = vec![f64::NAN; total_cells];
    let mut seen_counts = vec![0u32; total_cells];
    let mut finite_counts = if matches!(policy, JoinDuplicatePolicy::Mean) {
        vec![0u32; total_cells]
    } else {
        Vec::new()
    };
    let mut warnings = Vec::new();

    for (si, s) in visible.iter().enumerate() {
        let row_offset = si * stride;
        let len = s.source.len();
        for i in 0..len {
            let lbl = s.source.label_str(i);
            if let Some(&col) = index_by_label.get(lbl.as_ref()) {
                let cell = row_offset + col;
                let v = s.source.value_at(i);
                let count = seen_counts[cell] + 1;
                seen_counts[cell] = count;
                if count == 1 {
                    matrix[cell] = v;
                    if !finite_counts.is_empty() && v.is_finite() {
                        finite_counts[cell] = 1;
                    }
                } else {
                    accumulate_duplicate(&mut matrix, &mut finite_counts, cell, v, policy);
                }
            }
        }
        for (col, label) in labels.iter().enumerate() {
            let cell = row_offset + col;
            if seen_counts[cell] > 1 {
                warnings.push(SceneWarning::DuplicateJoinedLabel {
                    series_name: Arc::clone(&s.name),
                    label: label.clone(),
                    occurrences: seen_counts[cell] as usize,
                });
            }
        }
    }
    (labels, matrix, stride, warnings)
}

pub(super) fn compute_side_minmax(
    visible: &[VisibleSeries<'_>],
    n: usize,
    target_side: Option<YAxisSide>,
    log_mode: bool,
    is_bar: bool,
    value_at: &impl Fn(usize, usize) -> f64,
) -> (f64, f64) {
    let mut mn = f64::INFINITY;
    let mut pos_mn = f64::INFINITY;
    let mut mx = f64::NEG_INFINITY;
    for (si, s) in visible.iter().enumerate() {
        if let Some(ts) = target_side
            && s.y_axis != ts
        {
            continue;
        }
        for pos in 0..n {
            let v = value_at(si, pos);
            if v.is_finite() {
                mn = mn.min(v);
                if v > 0.0 {
                    pos_mn = pos_mn.min(v);
                }
                mx = mx.max(v);
            }
        }
    }
    if !mn.is_finite() || !mx.is_finite() {
        (if log_mode { 1.0 } else { 0.0 }, 10.0)
    } else if log_mode {
        let lo = if pos_mn.is_finite() { pos_mn } else { 1.0 };
        let scaled = lo * 10.0;
        let hi_floor = if scaled.is_finite() { scaled } else { f64::MAX };
        (lo, mx.max(hi_floor))
    } else {
        if is_bar {
            mn = mn.min(0.0);
            mx = mx.max(0.0);
        }
        if is_flat_span(mn, mx) && mn >= 0.0 {
            let hi = if mx == 0.0 {
                10.0
            } else {
                let scaled = mx * 1.2;
                if scaled.is_finite() { scaled } else { f64::MAX }
            };
            (0.0, hi)
        } else {
            (mn, mx)
        }
    }
}
