//! Pure-Rust financial series transforms and technical indicator helpers.
//!
//! All functions follow the crate's invalid-input contract: non-finite values (`NaN`,
//! `±Infinity`), `period == 0`, and extreme finite magnitudes (e.g. `±1e308`) never panic
//! or overflow intermediate sums.

#[cfg(test)]
mod tests;
mod waterfall;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::data::{Candle, ChartSeries, DataPoint};

pub use waterfall::{WaterfallStep, WaterfallStepKind, compute_waterfall_steps};

/// Upper, middle (SMA), and lower Bollinger Band values aligned 1:1 with the input slice.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BollingerBands {
    /// Upper band (`middle + std_dev_mult * std_dev`), `NaN` during warmup or non-finite windows.
    pub upper: Vec<f64>,
    /// Middle band (simple moving average), `NaN` during warmup or non-finite windows.
    pub middle: Vec<f64>,
    /// Lower band (`middle - std_dev_mult * std_dev`), `NaN` during warmup or non-finite windows.
    pub lower: Vec<f64>,
}

/// Computes an overflow-safe arithmetic mean over `window`, returning `None` if any element
/// is non-finite or `window` is empty.
#[inline]
fn window_mean_safe(window: &[f64]) -> Option<f64> {
    let n = window.len();
    if n == 0 {
        return None;
    }
    let inv = 1.0 / (n as f64);
    let mut acc = 0.0_f64;
    for &v in window {
        if !v.is_finite() {
            return None;
        }
        acc += v * inv;
    }
    acc.is_finite().then_some(acc)
}

/// Computes an overflow-safe population standard deviation around `mean` for a finite `window`.
///
/// Scales deviations by `max_abs` before squaring so extreme finite inputs (e.g. `±1e308`)
/// never overflow to `Infinity`.
#[inline]
fn window_std_dev_safe(window: &[f64], mean: f64) -> f64 {
    let n = window.len();
    if n <= 1 {
        return 0.0;
    }
    let mut max_abs = mean.abs();
    for &v in window {
        let a = v.abs();
        if a > max_abs {
            max_abs = a;
        }
    }
    if max_abs == 0.0 || !max_abs.is_finite() {
        return 0.0;
    }
    // Divide both operands by 2 before subtracting so `v * 0.5 - mean * 0.5` cannot overflow
    // even when `v == f64::MAX` and `mean == -f64::MAX`.
    let half_mean = mean * 0.5;
    let inv_scale = 1.0 / max_abs;
    let inv_n = 1.0 / (n as f64);
    let mut var_scaled = 0.0_f64;
    for &v in window {
        let d = (v * 0.5 - half_mean) * inv_scale;
        var_scaled += (d * d) * inv_n;
    }
    // `d` was halved, so `sqrt(var_scaled)` equals `0.5 * std_dev / max_abs`.
    let half_std = var_scaled.sqrt() * max_abs;
    let full = half_std * 2.0;
    if full.is_finite() { full } else { half_std }
}

/// Transforms standard OHLC [`Candle`] bars into smoothed Heikin-Ashi candles.
///
/// - `ha_close = (open + high + low + close) / 4`
/// - First valid candle: `ha_open = (open + close) / 2`
/// - Subsequent candles: `ha_open = (prev_ha_open + prev_ha_close) / 2`
/// - `ha_high = max(high, ha_open, ha_close)`
/// - `ha_low = min(low, ha_open, ha_close)`
///
/// Non-finite candles are preserved as `NaN` bars without poisoning subsequent valid candles.
#[must_use]
pub fn heikin_ashi(candles: &[Candle]) -> Vec<Candle> {
    let mut out = Vec::with_capacity(candles.len());
    let mut prev: Option<(f64, f64)> = None;

    for c in candles {
        if !(c.open.is_finite() && c.high.is_finite() && c.low.is_finite() && c.close.is_finite()) {
            out.push(Candle {
                label: c.label.clone(),
                open: f64::NAN,
                high: f64::NAN,
                low: f64::NAN,
                close: f64::NAN,
            });
            continue;
        }
        let ha_close = c.open * 0.25 + c.high * 0.25 + c.low * 0.25 + c.close * 0.25;
        let ha_open = match prev {
            Some((po, pc)) => po * 0.5 + pc * 0.5,
            None => c.open * 0.5 + c.close * 0.5,
        };
        let ha_high = c.high.max(ha_open).max(ha_close);
        let ha_low = c.low.min(ha_open).min(ha_close);
        prev = Some((ha_open, ha_close));
        out.push(Candle {
            label: c.label.clone(),
            open: ha_open,
            high: ha_high,
            low: ha_low,
            close: ha_close,
        });
    }
    out
}

/// Simple Moving Average (SMA) aligned 1:1 with `values`.
///
/// Indices `0..period - 1` (and any window containing a non-finite value) yield `f64::NAN`.
/// Returns all `f64::NAN` when `period == 0`.
#[must_use]
pub fn sma(values: &[f64], period: usize) -> Vec<f64> {
    let n = values.len();
    let mut out = vec![f64::NAN; n];
    if period == 0 || period > n {
        return out;
    }
    for i in (period - 1)..n {
        let start = i + 1 - period;
        if let Some(m) = window_mean_safe(&values[start..=i]) {
            out[i] = m;
        }
    }
    out
}

/// Exponential Moving Average (EMA) aligned 1:1 with `values`.
///
/// Uses smoothing factor `alpha = 2 / (period + 1)` seeded with the first contiguous
/// finite `period`-bar SMA. Non-finite inputs after seeding emit `f64::NAN` while preserving
/// the prior finite EMA state so single missing bars do not wipe out the rest of the series.
/// Returns all `f64::NAN` when `period == 0`.
#[must_use]
pub fn ema(values: &[f64], period: usize) -> Vec<f64> {
    let n = values.len();
    let mut out = vec![f64::NAN; n];
    if period == 0 || period > n {
        return out;
    }
    let alpha = 2.0 / (period as f64 + 1.0);
    let one_minus_alpha = 1.0 - alpha;

    let mut state: Option<f64> = None;
    let mut finite_run = 0usize;

    for i in 0..n {
        let v = values[i];
        if !v.is_finite() {
            finite_run = 0;
            continue;
        }
        if let Some(prev) = state {
            let next = prev * one_minus_alpha + v * alpha;
            state = Some(next);
            out[i] = next;
        } else {
            finite_run += 1;
            if finite_run >= period {
                let start = i + 1 - period;
                if let Some(seed) = window_mean_safe(&values[start..=i]) {
                    state = Some(seed);
                    out[i] = seed;
                }
            }
        }
    }
    out
}

/// Bollinger Bands (middle SMA ± `std_dev_mult` × population standard deviation) aligned 1:1
/// with `values`.
///
/// Returns all `f64::NAN` when `period == 0`, `std_dev_mult` is non-finite, or `std_dev_mult < 0.0`.
#[must_use]
pub fn bollinger_bands(values: &[f64], period: usize, std_dev_mult: f64) -> BollingerBands {
    let n = values.len();
    let mut upper = vec![f64::NAN; n];
    let mut middle = vec![f64::NAN; n];
    let mut lower = vec![f64::NAN; n];

    if period == 0 || period > n || !std_dev_mult.is_finite() || std_dev_mult < 0.0 {
        return BollingerBands { upper, middle, lower };
    }

    for i in (period - 1)..n {
        let start = i + 1 - period;
        let window = &values[start..=i];
        if let Some(mean) = window_mean_safe(window) {
            let sd = window_std_dev_safe(window, mean);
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
    }

    BollingerBands { upper, middle, lower }
}

/// Builds a [`ChartSeries`] overlay computing the `period`-bar SMA of candle `close` prices.
#[must_use]
pub fn candle_sma(candles: &[Candle], period: usize) -> ChartSeries {
    let closes: Vec<f64> = candles.iter().map(|c| c.close).collect();
    let vals = sma(&closes, period);
    let points =
        candles.iter().zip(vals).map(|(c, v)| DataPoint::new(c.label.clone(), v)).collect();
    ChartSeries::new(format!("SMA({period})"), points)
}

/// Builds a [`ChartSeries`] overlay computing the `period`-bar EMA of candle `close` prices.
#[must_use]
pub fn candle_ema(candles: &[Candle], period: usize) -> ChartSeries {
    let closes: Vec<f64> = candles.iter().map(|c| c.close).collect();
    let vals = ema(&closes, period);
    let points =
        candles.iter().zip(vals).map(|(c, v)| DataPoint::new(c.label.clone(), v)).collect();
    ChartSeries::new(format!("EMA({period})"), points)
}

/// Builds three [`ChartSeries`] overlays (`[upper, middle, lower]`) for Bollinger Bands
/// computed over candle `close` prices.
#[must_use]
pub fn candle_bollinger_bands(
    candles: &[Candle],
    period: usize,
    std_dev_mult: f64,
) -> [ChartSeries; 3] {
    let closes: Vec<f64> = candles.iter().map(|c| c.close).collect();
    let bands = bollinger_bands(&closes, period, std_dev_mult);
    let mk = |name: String, vals: Vec<f64>| {
        let points =
            candles.iter().zip(vals).map(|(c, v)| DataPoint::new(c.label.clone(), v)).collect();
        ChartSeries::new(name, points)
    };
    [
        mk(format!("BB Upper({period})"), bands.upper),
        mk(format!("BB Mid({period})"), bands.middle),
        mk(format!("BB Lower({period})"), bands.lower),
    ]
}
