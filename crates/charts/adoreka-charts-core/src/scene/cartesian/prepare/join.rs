//! Dense flat-matrix label join and per-side Y-axis min/max bounds for Cartesian scenes.

use std::collections::HashMap;
use std::sync::Arc;

use crate::data::YAxisSide;

use super::super::super::{JoinDuplicatePolicy, SceneWarning, VisibleSeries};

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
                    match policy {
                        JoinDuplicatePolicy::Last => {
                            matrix[cell] = v;
                        }
                        JoinDuplicatePolicy::First => {}
                        JoinDuplicatePolicy::Sum | JoinDuplicatePolicy::Mean => {
                            if v.is_finite() {
                                if matrix[cell].is_finite() {
                                    matrix[cell] += v;
                                } else {
                                    matrix[cell] = v;
                                }
                                if !finite_counts.is_empty() {
                                    finite_counts[cell] += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        for (col, label) in labels.iter().enumerate() {
            let cell = row_offset + col;
            if !finite_counts.is_empty() && finite_counts[cell] > 1 {
                matrix[cell] /= f64::from(finite_counts[cell]);
            }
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
        let hi = mx.max(lo * 10.0);
        (lo, hi)
    } else {
        if is_bar {
            mn = mn.min(0.0);
            mx = mx.max(0.0);
        }
        if (mx - mn).abs() < 1e-12 && mn >= 0.0 { (0.0, (mx * 1.2).max(10.0)) } else { (mn, mx) }
    }
}
