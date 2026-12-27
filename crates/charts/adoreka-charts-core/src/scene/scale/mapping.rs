//! Axis [`Scale`] mapping, inversion, and tick generation (including `log_ticks`).

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::math::nice_ticks;

use super::time_ticks;

/// Pure-Rust continuous or categorical axis scale mapping domain values to pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum Scale {
    /// `Category` variant.
    Category {
        /// Public API item.
        count: usize,
        /// Public API item.
        range_start: f64,
        /// Public API item.
        range_end: f64,
        /// Public API item.
        padded: bool,
    },
    /// `Linear` variant.
    Linear {
        /// Public API item.
        domain_min: f64,
        /// Public API item.
        domain_max: f64,
        /// Public API item.
        range_start: f64,
        /// Public API item.
        range_end: f64,
    },
    /// `Log` variant.
    Log {
        /// Public API item.
        base: f64,
        /// Public API item.
        domain_min: f64,
        /// Public API item.
        domain_max: f64,
        /// Public API item.
        range_start: f64,
        /// Public API item.
        range_end: f64,
    },
    /// `Time` variant.
    Time {
        /// Public API item.
        domain_min_ms: f64,
        /// Public API item.
        domain_max_ms: f64,
        /// Public API item.
        range_start: f64,
        /// Public API item.
        range_end: f64,
    },
}

impl Scale {
    /// Returns the `(min, max)` numeric domain span of this scale (`(0.0, count - 1)` for `Category`).
    #[must_use]
    pub const fn domain(&self) -> (f64, f64) {
        match *self {
            Self::Category { count, .. } => (0.0, count.saturating_sub(1) as f64),
            Self::Linear { domain_min, domain_max, .. }
            | Self::Log { domain_min, domain_max, .. } => (domain_min, domain_max),
            Self::Time { domain_min_ms, domain_max_ms, .. } => (domain_min_ms, domain_max_ms),
        }
    }

    /// Returns the `(start, end)` pixel output range of this scale.
    #[must_use]
    pub const fn range(&self) -> (f64, f64) {
        match *self {
            Self::Category { range_start, range_end, .. }
            | Self::Linear { range_start, range_end, .. }
            | Self::Log { range_start, range_end, .. }
            | Self::Time { range_start, range_end, .. } => (range_start, range_end),
        }
    }

    #[inline]
    fn sanitize_log_params(base: f64, domain_min: f64, domain_max: f64) -> (f64, f64, f64) {
        let b = if base.is_finite() && base > 1.0 { base } else { 10.0 };
        let lo = if domain_min.is_finite() && domain_min > 0.0 { domain_min } else { 1e-9 };
        let hi = if domain_max.is_finite() && domain_max > lo { domain_max } else { lo * b };
        (b, lo, hi)
    }

    /// Maps a domain value (or category index) into pixel range coordinates.
    #[must_use]
    pub fn map(&self, value: f64) -> f64 {
        match *self {
            Self::Category { count, range_start, range_end, padded } => {
                if count == 0 {
                    return range_start;
                }
                let span = range_end - range_start;
                if padded {
                    let step = span / count as f64;
                    range_start + (value + 0.5) * step
                } else if count == 1 {
                    range_start + span * 0.5
                } else {
                    range_start + (value / (count - 1) as f64) * span
                }
            }
            Self::Linear { domain_min, domain_max, range_start, range_end } => {
                let d_span = domain_max - domain_min;
                if d_span == 0.0 {
                    return range_start;
                }
                let t = if d_span.is_finite() {
                    (value - domain_min) / d_span
                } else {
                    let hd = domain_max * 0.5 - domain_min * 0.5;
                    if hd == 0.0 || !hd.is_finite() {
                        return range_start;
                    }
                    (value * 0.5 - domain_min * 0.5) / hd
                };
                range_start + t * (range_end - range_start)
            }
            Self::Log { base, domain_min, domain_max, range_start, range_end } => {
                if value.is_nan() {
                    return f64::NAN;
                }
                let (b, lo, hi) = Self::sanitize_log_params(base, domain_min, domain_max);
                let safe_v = value.max(lo);
                let log_lo = lo.log(b);
                let log_hi = hi.log(b);
                let denom = (log_hi - log_lo).max(1e-12);
                let t = (safe_v.log(b) - log_lo) / denom;
                range_start + t * (range_end - range_start)
            }
            Self::Time { domain_min_ms, domain_max_ms, range_start, range_end } => {
                if !value.is_finite() || !domain_min_ms.is_finite() || !domain_max_ms.is_finite() {
                    return f64::NAN;
                }
                let d_span = domain_max_ms - domain_min_ms;
                if d_span == 0.0 {
                    return range_start;
                }
                let t = if d_span.is_finite() {
                    (value - domain_min_ms) / d_span
                } else {
                    let hd = domain_max_ms * 0.5 - domain_min_ms * 0.5;
                    if hd == 0.0 || !hd.is_finite() {
                        return range_start;
                    }
                    (value * 0.5 - domain_min_ms * 0.5) / hd
                };
                range_start + t * (range_end - range_start)
            }
        }
    }

    /// Inverse mapping from pixel coordinate back to domain space.
    #[must_use]
    pub fn invert(&self, px: f64) -> f64 {
        match *self {
            Self::Category { count, range_start, range_end, padded } => {
                if count == 0 {
                    return 0.0;
                }
                let span = range_end - range_start;
                if span.abs() <= 1e-12 {
                    return 0.0;
                }
                let t = (px - range_start) / span;
                if padded {
                    (t * count as f64 - 0.5).clamp(0.0, (count - 1) as f64)
                } else if count == 1 {
                    0.0
                } else {
                    (t * (count - 1) as f64).clamp(0.0, (count - 1) as f64)
                }
            }
            Self::Linear { domain_min, domain_max, range_start, range_end } => {
                let r_span = range_end - range_start;
                if r_span.abs() <= 1e-12 {
                    return domain_min;
                }
                let t = (px - range_start) / r_span;
                let span = domain_max - domain_min;
                if span.is_finite() {
                    domain_min + t * span
                } else {
                    let half = domain_max * 0.5 - domain_min * 0.5;
                    domain_min + (t * 2.0) * half
                }
            }
            Self::Log { base, domain_min, domain_max, range_start, range_end } => {
                if !px.is_finite() {
                    return f64::NAN;
                }
                let (b, lo, hi) = Self::sanitize_log_params(base, domain_min, domain_max);
                let r_span = range_end - range_start;
                if r_span.abs() <= 1e-12 {
                    return lo;
                }
                let t = (px - range_start) / r_span;
                let log_lo = lo.log(b);
                let log_hi = hi.log(b);
                b.powf(log_lo + t * (log_hi - log_lo))
            }
            Self::Time { domain_min_ms, domain_max_ms, range_start, range_end } => {
                if !px.is_finite() {
                    return f64::NAN;
                }
                let r_span = range_end - range_start;
                if r_span.abs() <= 1e-12 {
                    return domain_min_ms;
                }
                let t = (px - range_start) / r_span;
                let span = domain_max_ms - domain_min_ms;
                if span.is_finite() {
                    domain_min_ms + t * span
                } else {
                    let half = domain_max_ms * 0.5 - domain_min_ms * 0.5;
                    domain_min_ms + (t * 2.0) * half
                }
            }
        }
    }

    /// Generates human-readable tick positions in domain space.
    #[must_use]
    pub fn ticks(&self, target_count: usize) -> Vec<f64> {
        let count = target_count.max(2);
        match *self {
            Self::Category { count: n, .. } => {
                if n == 0 {
                    return Vec::new();
                }
                let step = if n > count { n.div_ceil(count) } else { 1 };
                (0..n).step_by(step).map(|i| i as f64).collect()
            }
            Self::Linear { domain_min, domain_max, .. } => {
                nice_ticks(domain_min, domain_max, count)
            }
            Self::Log { base, domain_min, domain_max, .. } => {
                log_ticks(domain_min, domain_max, base)
            }
            Self::Time { domain_min_ms, domain_max_ms, .. } => {
                time_ticks(domain_min_ms, domain_max_ms, count)
            }
        }
    }

    /// Generates ticks filtered strictly within `[domain_min, domain_max]` (for fixed domains).
    pub fn ticks_in_domain(&self, target_count: usize) -> Vec<f64> {
        let raw = self.ticks(target_count);
        match *self {
            Self::Linear { domain_min, domain_max, .. }
            | Self::Log { domain_min, domain_max, .. } => {
                let eps = (domain_max * 0.5 - domain_min * 0.5).abs() * 2e-6;
                let mut filtered: Vec<f64> = raw
                    .into_iter()
                    .filter(|&v| v >= domain_min - eps && v <= domain_max + eps)
                    .collect();
                if filtered.len() < 2 {
                    filtered = vec![domain_min, domain_max];
                }
                filtered
            }
            Self::Time { domain_min_ms, domain_max_ms, .. } => {
                let mut filtered: Vec<f64> = raw
                    .into_iter()
                    .filter(|&v| v >= domain_min_ms - 1.0 && v <= domain_max_ms + 1.0)
                    .collect();
                if filtered.len() < 2 {
                    filtered = vec![domain_min_ms, domain_max_ms];
                }
                filtered
            }
            Self::Category { .. } => raw,
        }
    }
}

/// Computes clean logarithmic ticks (`base^k`) spanning `[min, max]` using overflow-safe `i64`
/// exponent arithmetic clamped to `i32` before `powi`.
pub fn log_ticks(min: f64, max: f64, base: f64) -> Vec<f64> {
    let b = if base.is_finite() && base > 1.0 { base } else { 10.0 };
    let lo = if min.is_finite() && min > 0.0 { min } else { 1.0 };
    let hi = if max.is_finite() && max > lo { max } else { lo * b };
    let raw_lo = lo.log(b).floor();
    let raw_hi = hi.log(b).ceil();
    let exp_lo = (if raw_lo.is_finite() { raw_lo } else { 0.0 })
        .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i64;
    let exp_hi = (if raw_hi.is_finite() { raw_hi } else { (exp_lo.saturating_add(1)) as f64 })
        .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i64;

    let mut out = Vec::new();
    let max_steps: i64 = 24;
    let span = exp_hi.saturating_sub(exp_lo).max(1);
    let step = if span > max_steps { span.saturating_add(max_steps - 1) / max_steps } else { 1 };
    let mut e = exp_lo;
    while e <= exp_hi && out.len() <= max_steps as usize + 2 {
        let clamped_e = e.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        let v = b.powi(clamped_e);
        if v.is_finite() {
            out.push(v);
        }
        match e.checked_add(step) {
            Some(next) if next > e => e = next,
            _ => break,
        }
    }
    if out.len() < 2 {
        let next_e =
            exp_lo.saturating_add(1).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        let v = b.powi(next_e);
        if v.is_finite() {
            out.push(v);
        }
    }
    out
}
