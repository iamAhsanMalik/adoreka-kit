//! Index-only single- and multi-series Largest-Triangle-Three-Buckets (LTTB) downsampling
//! and Heckbert nice-tick calculation.

mod gaps;
mod multi;

use crate::data::DataPoint;

use gaps::lttb_by_with_gaps;
pub use multi::lttb_downsample_multi;

/// Computes clean, human-readable axis ticks covering `[min, max]`.
pub fn nice_ticks(min: f64, max: f64, target_count: usize) -> Vec<f64> {
    let count = target_count.max(2);
    let (mut lo, mut hi) = match (min.is_finite(), max.is_finite()) {
        (true, true) => (min, max),
        (true, false) => (min, min + 1.0),
        (false, true) => (max - 1.0, max),
        (false, false) => (0.0, 10.0),
    };
    if lo > hi {
        std::mem::swap(&mut lo, &mut hi);
    }
    let scale_ref = lo.abs().max(hi.abs());
    let flat_span =
        if scale_ref == 0.0 { true } else { (hi - lo).abs() <= f64::EPSILON * scale_ref * 4.0 };
    if flat_span {
        if lo == 0.0 && hi == 0.0 {
            lo = 0.0;
            hi = 10.0;
        } else {
            let pad = (lo.abs() * 0.1).max(f64::MIN_POSITIVE * 1e6);
            lo = (lo - pad).clamp(-f64::MAX, f64::MAX);
            hi = (hi + pad).clamp(-f64::MAX, f64::MAX);
        }
    }
    let raw_step = (hi / count as f64) - (lo / count as f64);
    if !raw_step.is_finite() || raw_step <= 0.0 {
        return vec![lo];
    }
    let mag = 10.0_f64.powf(raw_step.log10().floor());
    if !mag.is_finite() || mag <= 0.0 {
        return vec![lo, hi];
    }
    let norm = raw_step / mag;
    let nice_step = if norm <= 1.0 {
        1.0 * mag
    } else if norm <= 2.0 {
        2.0 * mag
    } else if norm <= 2.5 {
        2.5 * mag
    } else if norm <= 5.0 {
        5.0 * mag
    } else {
        10.0 * mag
    };
    if !nice_step.is_finite() || nice_step <= 0.0 {
        return vec![lo, hi];
    }
    let start = (lo / nice_step).floor() * nice_step;
    let end = (hi / nice_step).ceil() * nice_step;
    let max_ticks = count.saturating_mul(2).max(32);
    let zero_tol = nice_step * 1e-9;
    let mut out = Vec::new();
    let mut prev_v = start;
    for k in 0..max_ticks {
        let step_offset = (k as f64) * nice_step;
        let v = if step_offset.is_finite() { start + step_offset } else { prev_v + nice_step };
        if !v.is_finite() || v > end + nice_step * 0.001 {
            break;
        }
        prev_v = v;
        out.push(if v.abs() < zero_tol { 0.0 } else { v });
    }
    if out.is_empty() {
        out.push(lo);
    }
    if hi.is_finite() && out.last().is_some_and(|&last| last < hi - nice_step * 1e-6) {
        out.push(hi);
    }
    out
}

/// Computes overflow-safe `(lo, inv_span, scale)` normalization factors for one series.
/// Maps finite values into `[0.0, 1.0]` using a `0.5` pre-scale whenever `hi - lo` overflows.
pub(super) fn compute_series_norm<F: Fn(usize) -> f64>(n: usize, y_at: &F) -> (f64, f64, f64) {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for i in 0..n {
        let v = y_at(i);
        if v.is_finite() {
            if v < lo {
                lo = v;
            }
            if v > hi {
                hi = v;
            }
        }
    }
    if !lo.is_finite() || !hi.is_finite() || hi <= lo {
        return (0.0, 0.0, 1.0);
    }
    let span = hi - lo;
    if span.is_finite() && (1.0 / span).is_finite() {
        (lo, 1.0 / span, 1.0)
    } else {
        let half_span = hi * 0.5 - lo * 0.5;
        if half_span.is_finite() && half_span > 0.0 && (1.0 / half_span).is_finite() {
            (lo * 0.5, 1.0 / half_span, 0.5)
        } else {
            (0.0, 0.0, 1.0)
        }
    }
}

#[inline]
pub(super) fn normalize_sample(v: f64, lo: f64, inv: f64, k: f64) -> f64 {
    if inv == 0.0 { 0.0 } else { (v * k - lo) * inv }
}

/// Single-series LTTB inner loop on an all-finite slice (no gap recursion).
/// Normalizes `y` into `[0.0, 1.0]` so bucket means and triangle areas never overflow on `±1e308`.
pub(super) fn lttb_finite_run<F: Fn(usize) -> f64>(
    n: usize,
    y_at: &F,
    threshold: usize,
) -> Vec<usize> {
    if threshold == 0 || n == 0 {
        return Vec::new();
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
    let (lo, inv, k) = compute_series_norm(n, y_at);
    let mut out = Vec::with_capacity(threshold);
    out.push(0);
    let bucket_size = (n - 2) as f64 / (threshold - 2) as f64;
    let mut a = 0usize;
    for i in 0..(threshold - 2) {
        let avg_start = (((i + 1) as f64) * bucket_size).floor() as usize + 1;
        let avg_end = ((((i + 2) as f64) * bucket_size).floor() as usize + 1).min(n);
        let mut avg_x = 0.0;
        let mut avg_y = 0.0;
        let mut finite_cnt = 0usize;
        for idx in avg_start..avg_end {
            let v = y_at(idx);
            if v.is_finite() {
                avg_x += idx as f64;
                avg_y += normalize_sample(v, lo, inv, k);
                finite_cnt += 1;
            }
        }
        if finite_cnt > 0 {
            let inv_cnt = 1.0 / (finite_cnt as f64);
            avg_x *= inv_cnt;
            avg_y *= inv_cnt;
        } else {
            avg_x = avg_start as f64;
            avg_y = 0.0;
        }
        let range_start = ((i as f64) * bucket_size).floor() as usize + 1;
        let range_end = ((((i + 1) as f64) * bucket_size).floor() as usize + 1).min(n - 1);
        let ax = a as f64;
        let a_raw = y_at(a);
        let ay = if a_raw.is_finite() { normalize_sample(a_raw, lo, inv, k) } else { 0.0 };
        let dx_a_avg = ax - avg_x;
        let dy_avg_a = avg_y - ay;
        let mut max_area = -1.0_f64;
        let mut best_idx = range_start;
        for idx in range_start..range_end {
            let v = y_at(idx);
            if !v.is_finite() {
                continue;
            }
            let nv = normalize_sample(v, lo, inv, k);
            let area = (dx_a_avg * (nv - ay) - (ax - idx as f64) * dy_avg_a).abs();
            if area.is_finite() && area > max_area {
                max_area = area;
                best_idx = idx;
            }
        }
        out.push(best_idx);
        a = best_idx;
    }
    out.push(n - 1);
    out
}

/// Index-only single-series LTTB downsampling over any indexed Y accessor.
/// Non-finite values are preserved at outage boundaries so short `NaN` gaps are never hidden.
pub fn lttb_downsample_by(n: usize, y_at: impl Fn(usize) -> f64, threshold: usize) -> Vec<usize> {
    if threshold == 0 || n == 0 {
        return Vec::new();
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
    let (lo, inv, k) = compute_series_norm(n, &y_at);
    let mut out = Vec::with_capacity(threshold);
    out.push(0);

    let bucket_size = (n - 2) as f64 / (threshold - 2) as f64;
    let mut a = 0usize;
    let mut had_mixed_gap = false;

    for i in 0..(threshold - 2) {
        let avg_start = (((i + 1) as f64) * bucket_size).floor() as usize + 1;
        let avg_end = ((((i + 2) as f64) * bucket_size).floor() as usize + 1).min(n);

        let mut avg_x = 0.0;
        let mut avg_y = 0.0;
        let mut finite_cnt = 0usize;
        for idx in avg_start..avg_end {
            let v = y_at(idx);
            if v.is_finite() {
                avg_x += idx as f64;
                avg_y += normalize_sample(v, lo, inv, k);
                finite_cnt += 1;
            }
        }
        if finite_cnt > 0 {
            let inv_cnt = 1.0 / (finite_cnt as f64);
            avg_x *= inv_cnt;
            avg_y *= inv_cnt;
        } else {
            avg_x = avg_start as f64;
            avg_y = 0.0;
        }

        let range_start = ((i as f64) * bucket_size).floor() as usize + 1;
        let range_end = ((((i + 1) as f64) * bucket_size).floor() as usize + 1).min(n - 1);

        let ax = a as f64;
        let a_raw = y_at(a);
        let ay = if a_raw.is_finite() { normalize_sample(a_raw, lo, inv, k) } else { 0.0 };
        let dx_a_avg = ax - avg_x;
        let dy_avg_a = avg_y - ay;
        let mut max_area = -1.0_f64;
        let mut best_idx = range_start;
        let mut bucket_has_nan = false;

        for idx in range_start..range_end {
            let v = y_at(idx);
            if !v.is_finite() {
                bucket_has_nan = true;
                continue;
            }
            let nv = normalize_sample(v, lo, inv, k);
            let area = (dx_a_avg * (nv - ay) - (ax - idx as f64) * dy_avg_a).abs();
            if area.is_finite() && area > max_area {
                max_area = area;
                best_idx = idx;
            }
        }
        if bucket_has_nan && max_area >= 0.0 {
            had_mixed_gap = true;
        }
        out.push(best_idx);
        a = best_idx;
    }

    out.push(n - 1);
    if had_mixed_gap {
        return lttb_by_with_gaps(n, &y_at, threshold);
    }
    out
}

/// Index-only Largest-Triangle-Three-Buckets (LTTB) downsampling returning kept point indices.
/// Non-finite values are safely ignored in area averages so they never poison buckets.
pub fn lttb_downsample_indices(points: &[DataPoint], threshold: usize) -> Vec<usize> {
    lttb_downsample_by(points.len(), |i| points[i].value, threshold)
}

/// Largest-Triangle-Three-Buckets (LTTB) downsampling preserving visual extrema.
/// Non-finite values are safely ignored in area averages so they never poison buckets.
pub fn lttb_downsample(points: &[DataPoint], threshold: usize) -> Vec<DataPoint> {
    let indices = lttb_downsample_indices(points, threshold);
    let mut out = Vec::with_capacity(indices.len());
    for idx in indices {
        out.push(points[idx].clone());
    }
    out
}
