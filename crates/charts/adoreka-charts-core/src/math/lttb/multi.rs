//! Multi-series normalized LTTB downsampling in `O(N * S)` time.

use super::{compute_series_norm, lttb_downsample_by};

/// Inner normalized multi-series LTTB loop returning `(indices, had_mixed_gap)`.
fn lttb_multi_core<F: Fn(usize, usize) -> f64>(
    n: usize,
    series_count: usize,
    y_at: &F,
    norms: &[(f64, f64, f64)],
    threshold: usize,
) -> (Vec<usize>, bool) {
    if threshold >= n || n <= 2 {
        return ((0..n).collect(), false);
    }
    if threshold == 1 {
        return (vec![0], false);
    }
    if threshold == 2 {
        return (vec![0, n - 1], false);
    }
    let normalize = |s: usize, v: f64| -> f64 {
        let (lo, inv, k) = norms[s];
        if inv == 0.0 { 0.5 } else { (v * k - lo) * inv }
    };

    let mut out = Vec::with_capacity(threshold);
    out.push(0);

    let bucket_size = (n - 2) as f64 / (threshold - 2) as f64;
    let mut prev_a = 0usize;

    let mut avg_y = vec![0.0_f64; series_count];
    let mut finite_cnt = vec![0usize; series_count];
    let mut ay = vec![0.5_f64; series_count];
    let mut dy_avg_a = vec![0.0_f64; series_count];
    let mut seen_state = vec![0u8; series_count];
    let mut had_mixed_gap = false;

    for i in 0..(threshold - 2) {
        let avg_start = (((i + 1) as f64) * bucket_size).floor() as usize + 1;
        let avg_end = ((((i + 2) as f64) * bucket_size).floor() as usize + 1).min(n);

        avg_y.fill(0.0);
        finite_cnt.fill(0);
        let mut avg_x_sum = 0.0_f64;
        let mut avg_x_cnt = 0usize;

        for idx in avg_start..avg_end {
            let x = idx as f64;
            let mut any_finite = false;
            for s in 0..series_count {
                let v = y_at(s, idx);
                if v.is_finite() {
                    avg_y[s] += normalize(s, v);
                    finite_cnt[s] += 1;
                    any_finite = true;
                }
            }
            if any_finite {
                avg_x_sum += x;
                avg_x_cnt += 1;
            }
        }

        let avg_x = if avg_x_cnt > 0 { avg_x_sum / (avg_x_cnt as f64) } else { avg_start as f64 };
        let ax = prev_a as f64;
        let dx_a_avg = ax - avg_x;

        for s in 0..series_count {
            let a_raw = y_at(s, prev_a);
            ay[s] = if a_raw.is_finite() { normalize(s, a_raw) } else { 0.5 };
            let mean_y = if finite_cnt[s] > 0 { avg_y[s] / (finite_cnt[s] as f64) } else { 0.5 };
            dy_avg_a[s] = mean_y - ay[s];
        }

        let range_start = ((i as f64) * bucket_size).floor() as usize + 1;
        let range_end = ((((i + 1) as f64) * bucket_size).floor() as usize + 1).min(n - 1);

        let mut max_area = -1.0_f64;
        let mut best_idx = range_start;
        seen_state.fill(0);

        for idx in range_start..range_end {
            let dx = ax - idx as f64;
            let mut idx_area = -1.0_f64;
            for s in 0..series_count {
                let v = y_at(s, idx);
                if !v.is_finite() {
                    seen_state[s] |= 2;
                    continue;
                }
                seen_state[s] |= 1;
                let ny = normalize(s, v);
                let area = (dx_a_avg * (ny - ay[s]) - dx * dy_avg_a[s]).abs();
                if area > idx_area {
                    idx_area = area;
                }
            }
            if idx_area > max_area {
                max_area = idx_area;
                best_idx = idx;
            }
        }
        if seen_state.contains(&3) {
            had_mixed_gap = true;
        }

        out.push(best_idx);
        prev_a = best_idx;
    }

    out.push(n - 1);
    (out, had_mixed_gap)
}

/// Multi-series normalized LTTB downsampling in `O(N * S)` time.
///
/// Each series is normalized independently to `[0, 1]` over its finite `[min, max]` span
/// (constant or all-`NaN` series map to `0.5`) so dual Y-axis charts, orders-of-magnitude
/// differences, and negative troughs contribute equally when selecting bucket representatives.
/// Preserves both visual spikes and non-finite `NaN` outages within `threshold`.
pub fn lttb_downsample_multi(
    n: usize,
    series_count: usize,
    y_at: impl Fn(usize, usize) -> f64,
    threshold: usize,
) -> Vec<usize> {
    if series_count == 0 || threshold == 0 || n == 0 {
        return Vec::new();
    }
    if series_count == 1 {
        return lttb_downsample_by(n, |i| y_at(0, i), threshold);
    }
    if threshold >= n || n <= 2 {
        return (0..n).collect();
    }
    if threshold == 1 {
        return vec![0];
    }
    if threshold == 2 {
        return vec![0, n - 1];
    }

    let mut norms = Vec::with_capacity(series_count);
    for s in 0..series_count {
        norms.push(compute_series_norm(n, &|i| y_at(s, i)));
    }

    let (out, had_mixed_gap) = lttb_multi_core(n, series_count, &y_at, &norms, threshold);
    if !had_mixed_gap {
        return out;
    }

    let mut gaps: Vec<usize> = Vec::new();
    for s in 0..series_count {
        let mut in_gap = false;
        for idx in 1..(n - 1) {
            let fin = y_at(s, idx).is_finite();
            if !fin && !in_gap {
                gaps.push(idx);
                in_gap = true;
            } else if fin {
                in_gap = false;
            }
        }
    }
    gaps.sort_unstable();
    gaps.dedup();
    if gaps.is_empty() {
        return out;
    }

    if gaps.len() + 2 <= threshold {
        let lttb_budget = threshold - gaps.len();
        let (mut merged, _) = lttb_multi_core(n, series_count, &y_at, &norms, lttb_budget);
        merged.extend(gaps);
        merged.sort_unstable();
        merged.dedup();
        return merged;
    }

    let normalize = |s: usize, v: f64| -> f64 {
        let (lo, inv, k) = norms[s];
        if inv == 0.0 { 0.5 } else { (v * k - lo) * inv }
    };
    let mut dense = Vec::with_capacity(threshold);
    dense.push(0);
    let bucket_size = (n - 2) as f64 / (threshold - 2) as f64;
    let mut prev_finite: Vec<bool> = (0..series_count).map(|s| y_at(s, 0).is_finite()).collect();
    let mut prev_a = 0usize;
    for i in 0..(threshold - 2) {
        let range_start = ((i as f64) * bucket_size).floor() as usize + 1;
        let range_end = ((((i + 1) as f64) * bucket_size).floor() as usize + 1).min(n - 1);
        let mut gap_pick = None;
        let mut best_finite = None;
        let mut best_dist = -1.0_f64;
        for idx in range_start..range_end {
            let mut max_d = -1.0_f64;
            for (s, &was_finite) in prev_finite.iter().enumerate() {
                let v = y_at(s, idx);
                if !v.is_finite() {
                    if was_finite && gap_pick.is_none() {
                        gap_pick = Some(idx);
                    }
                    continue;
                }
                let pa = y_at(s, prev_a);
                let base = if pa.is_finite() { normalize(s, pa) } else { 0.5 };
                let d = (normalize(s, v) - base).abs();
                if d > max_d {
                    max_d = d;
                }
            }
            if max_d > best_dist {
                best_dist = max_d;
                best_finite = Some(idx);
            }
        }
        let pick = gap_pick.or(best_finite).unwrap_or(range_start);
        for (s, pf) in prev_finite.iter_mut().enumerate() {
            *pf = y_at(s, pick).is_finite();
        }
        dense.push(pick);
        prev_a = pick;
    }
    dense.push(n - 1);
    dense
}
