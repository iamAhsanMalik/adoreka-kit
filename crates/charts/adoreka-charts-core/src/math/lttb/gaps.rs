//! Gap-preserving single-series LTTB fallback when buckets mix finite samples and outages.

use super::lttb_finite_run;

fn lttb_downsample_by_uniform(n: usize, threshold: usize) -> Vec<usize> {
    if threshold >= n {
        return (0..n).collect();
    }
    let mut out = Vec::with_capacity(threshold);
    for i in 0..threshold {
        let idx = ((i as f64) * ((n - 1) as f64) / ((threshold - 1) as f64)).round() as usize;
        out.push(idx.min(n - 1));
    }
    out.sort_unstable();
    out.dedup();
    out
}

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
/// Gap-preserving fallback for single-series LTTB when at least one bucket mixes finite
/// samples and non-finite (`NaN`/`±Inf`) outages. Keeps contiguous finite run endpoints and
/// at least one non-finite separator per outage within `threshold`.
pub(super) fn lttb_by_with_gaps<F: Fn(usize) -> f64>(
    n: usize,
    y_at: &F,
    threshold: usize,
) -> Vec<usize> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < n {
        if y_at(i).is_finite() {
            let start = i;
            i += 1;
            while i < n && y_at(i).is_finite() {
                i += 1;
            }
            runs.push((start, i));
        } else {
            i += 1;
        }
    }
    if runs.is_empty() {
        return lttb_downsample_by_uniform(n, threshold);
    }

    let mut gaps: Vec<usize> = Vec::new();
    if runs[0].0 > 0 {
        gaps.push(0);
    }
    for w in runs.windows(2) {
        gaps.push(w[0].1);
    }
    if runs.last().is_some_and(|&(_, end)| end < n) {
        gaps.push(n - 1);
    }

    if gaps.len() <= threshold / 2 && threshold >= gaps.len() + runs.len() {
        let mut caps: Vec<usize> = vec![1; runs.len()];
        let mut remaining = (threshold - gaps.len()).saturating_sub(runs.len());

        let run_count = runs.len();
        if run_count > 0 && remaining > 0 {
            let last_k = run_count - 1;
            if runs[last_k].1 - runs[last_k].0 >= 2 && caps[last_k] < 2 {
                caps[last_k] = 2;
                remaining -= 1;
            }
        }
        if run_count > 1 && remaining > 0 && runs[0].1 - runs[0].0 >= 2 && caps[0] < 2 {
            caps[0] = 2;
            remaining -= 1;
        }
        for k in 0..run_count {
            if remaining == 0 {
                break;
            }
            if runs[k].1 - runs[k].0 >= 2 && caps[k] < 2 {
                caps[k] = 2;
                remaining -= 1;
            }
        }

        let spare_total: usize =
            runs.iter().zip(caps.iter()).map(|(&(s, e), &c)| (e - s).saturating_sub(c)).sum();
        if remaining > 0 && spare_total > 0 {
            let mut left = remaining;
            for (k, &(s, e)) in runs.iter().enumerate() {
                let spare = (e - s).saturating_sub(caps[k]);
                if spare == 0 || left == 0 {
                    continue;
                }
                let add = ((spare as f64 / spare_total as f64) * remaining as f64).floor() as usize;
                let take = add.min(spare).min(left);
                caps[k] += take;
                left -= take;
            }
            for (k, &(s, e)) in runs.iter().enumerate() {
                if left == 0 {
                    break;
                }
                let spare = (e - s).saturating_sub(caps[k]);
                if spare > 0 {
                    let take = spare.min(left);
                    caps[k] += take;
                    left -= take;
                }
            }
        }

        let mut out = Vec::with_capacity(threshold);
        for (k, (&(s, e), &cap)) in runs.iter().zip(caps.iter()).enumerate() {
            if cap == 1 {
                if k + 1 == run_count && e == n {
                    out.push(e - 1);
                } else {
                    out.push(s);
                }
            } else {
                let local = lttb_finite_run(e - s, &|j| y_at(s + j), cap);
                out.extend(local.into_iter().map(|j| s + j));
            }
        }
        out.extend(gaps);
        out.sort_unstable();
        out.dedup();
        debug_assert!(out.len() <= threshold);
        return out;
    }

    // Pathological dense alternating NaNs: emit one NaN separator whenever a mixed bucket
    // follows a finite point so outages stay visible without exceeding `threshold`.
    let mut out = Vec::with_capacity(threshold);
    out.push(0);
    let bucket_size = (n - 2) as f64 / (threshold - 2) as f64;
    let mut a = 0usize;
    let mut prev_finite = y_at(0).is_finite();
    for bi in 0..(threshold - 2) {
        let range_start = ((bi as f64) * bucket_size).floor() as usize + 1;
        let range_end = ((((bi + 1) as f64) * bucket_size).floor() as usize + 1).min(n - 1);
        let mut first_nan = None;
        let mut best_finite = None;
        let mut best_dist = -1.0_f64;
        let a_raw = y_at(a);
        let ay = if a_raw.is_finite() { a_raw } else { 0.0 };
        let half_ay = ay * 0.5;
        for idx in range_start..range_end {
            let v = y_at(idx);
            if v.is_finite() {
                // Half-scale operands before subtracting so `±1e308` cannot overflow to `Inf`.
                let d = (v * 0.5 - half_ay).abs();
                if d > best_dist {
                    best_dist = d;
                    best_finite = Some(idx);
                }
            } else if first_nan.is_none() {
                first_nan = Some(idx);
            }
        }
        let pick = if prev_finite && first_nan.is_some() {
            prev_finite = false;
            first_nan.unwrap_or(range_start)
        } else if let Some(fi) = best_finite {
            prev_finite = true;
            fi
        } else {
            prev_finite = false;
            first_nan.unwrap_or(range_start)
        };
        out.push(pick);
        a = pick;
    }
    out.push(n - 1);
    out
}
