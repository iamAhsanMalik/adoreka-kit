//! `O(N)` sliding-window Simple Moving Average and Bollinger Bands with overflow safety.

use super::{BollingerBands, window_mean_safe, window_std_dev_safe};

const RESYNC_INTERVAL: usize = 256;
const SAFE_SQ_LIMIT: f64 = 1e150;
const CANCELLATION_RATIO: f64 = 1e-4;

/// Simple Moving Average (SMA) aligned 1:1 with `values` in `O(N)` time.
///
/// Indices `0..period - 1` (and any window containing a non-finite value) yield `f64::NAN`.
/// Periodically resyncs the accumulator via overflow-safe window summation to prevent drift
/// and preserve extreme-magnitude overflow safety (e.g. `±1e308`).
#[must_use]
pub fn sma(values: &[f64], period: usize) -> Vec<f64> {
    let n = values.len();
    let mut out = vec![f64::NAN; n];
    if period == 0 || period > n {
        return out;
    }
    let inv_n = 1.0 / (period as f64);
    let mut non_finite = 0usize;
    let mut acc = 0.0_f64;
    let mut steps_since_sync = 0usize;

    for (i, &v) in values.iter().enumerate() {
        if v.is_finite() {
            acc += v * inv_n;
        } else {
            non_finite += 1;
        }
        if i >= period {
            let old = values[i - period];
            if old.is_finite() {
                acc -= old * inv_n;
            } else {
                non_finite = non_finite.saturating_sub(1);
            }
        }
        if i + 1 < period || non_finite > 0 {
            continue;
        }
        steps_since_sync += 1;
        let need_sync = steps_since_sync >= RESYNC_INTERVAL || !acc.is_finite();
        let mean = if need_sync {
            steps_since_sync = 0;
            if let Some(m) = window_mean_safe(&values[i + 1 - period..=i]) {
                acc = m;
                Some(m)
            } else {
                None
            }
        } else {
            Some(acc)
        };
        if let Some(m) = mean {
            out[i] = m;
        }
    }
    out
}

/// Resyncs the shifted-baseline sliding variance state to the exact window mean and std dev.
#[inline]
fn resync_window(window: &[f64]) -> Option<(f64, f64, f64, f64, f64, f64, bool)> {
    let m = window_mean_safe(window)?;
    let sd_exact = window_std_dev_safe(window, m);
    if m.abs() <= SAFE_SQ_LIMIT && sd_exact <= SAFE_SQ_LIMIT {
        let mut s1 = 0.0_f64;
        let mut s2 = 0.0_f64;
        for &x in window {
            let d = x - m;
            s1 += d;
            s2 += d * d;
        }
        let bad = !s1.is_finite() || !s2.is_finite();
        Some((m, sd_exact, m, s1, s2, s2.max(0.0), bad))
    } else {
        Some((m, sd_exact, 0.0, 0.0, 0.0, 0.0, true))
    }
}

/// Bollinger Bands (middle SMA ± `std_dev_mult` × population standard deviation) in `O(N)` time.
///
/// Uses a shifted-baseline (`anchor`) sliding variance accumulator with periodic resync and
/// falls back to overflow-safe scaled standard deviation whenever the accumulator drifts,
/// encounters extreme magnitudes, or loses precision to catastrophic cancellation.
#[must_use]
pub fn bollinger_bands(values: &[f64], period: usize, std_dev_mult: f64) -> BollingerBands {
    let n = values.len();
    let mut upper = vec![f64::NAN; n];
    let mut middle = vec![f64::NAN; n];
    let mut lower = vec![f64::NAN; n];

    if period == 0 || period > n || !std_dev_mult.is_finite() || std_dev_mult < 0.0 {
        return BollingerBands { upper, middle, lower };
    }

    let inv_n = 1.0 / (period as f64);
    let mut non_finite = 0usize;
    let mut anchor = 0.0_f64;
    let mut has_anchor = false;
    let mut sum_d = 0.0_f64;
    let mut sum_d2 = 0.0_f64;
    let mut peak_sum_d2 = 0.0_f64;
    let mut steps_since_sync = 0usize;
    let mut need_resync = true;

    for (i, &v) in values.iter().enumerate() {
        if v.is_finite() {
            if !has_anchor {
                anchor = v;
                has_anchor = true;
            }
            let d = v - anchor;
            let d2 = d * d;
            sum_d += d;
            sum_d2 += d2;
            if d2.is_finite() && sum_d2.is_finite() {
                peak_sum_d2 = peak_sum_d2.max(sum_d2);
            }
        } else {
            non_finite += 1;
            need_resync = true;
        }
        if i >= period {
            let old = values[i - period];
            if old.is_finite() {
                let d = old - anchor;
                sum_d -= d;
                sum_d2 -= d * d;
            } else {
                non_finite = non_finite.saturating_sub(1);
                need_resync = true;
            }
        }
        if i + 1 < period || non_finite > 0 {
            continue;
        }

        let start = i + 1 - period;
        let window = &values[start..=i];
        steps_since_sync += 1;
        let mean_d = sum_d * inv_n;
        let mean_val = anchor + mean_d;
        let s2_mean = sum_d2 * inv_n;
        let var_raw = s2_mean - mean_d * mean_d;
        let peak_s2_mean = peak_sum_d2 * inv_n;
        let cancelled = (peak_s2_mean > 0.0 && var_raw <= peak_s2_mean * CANCELLATION_RATIO)
            || (anchor != 0.0 && mean_val.abs() <= anchor.abs() * CANCELLATION_RATIO);
        let bad_acc = !sum_d.is_finite()
            || !sum_d2.is_finite()
            || !mean_val.is_finite()
            || !var_raw.is_finite()
            || sum_d2 < 0.0
            || anchor.abs() > SAFE_SQ_LIMIT
            || cancelled;

        let (mean, sd) = if need_resync || steps_since_sync >= RESYNC_INTERVAL || bad_acc {
            steps_since_sync = 0;
            let Some((m, sd_exact, new_anchor, s1, s2, peak, bad)) = resync_window(window) else {
                need_resync = true;
                continue;
            };
            if bad {
                need_resync = true;
            } else {
                anchor = new_anchor;
                has_anchor = true;
                sum_d = s1;
                sum_d2 = s2;
                peak_sum_d2 = peak;
                need_resync = false;
            }
            (m, sd_exact)
        } else {
            (mean_val, var_raw.max(0.0).sqrt())
        };

        let offset = sd * std_dev_mult;
        let hi = mean + offset;
        let lo = mean - offset;
        middle[i] = mean;
        upper[i] = if hi.is_finite() {
            hi
        } else if offset > 0.0 {
            f64::MAX
        } else {
            mean
        };
        lower[i] = if lo.is_finite() {
            lo
        } else if offset > 0.0 {
            f64::MIN
        } else {
            mean
        };
    }

    BollingerBands { upper, middle, lower }
}
