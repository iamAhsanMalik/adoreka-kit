//! Logarithmic axis tick generation respecting `target_count` and sub-decade domains.

use crate::math::nice_ticks;

const DEFAULT_LOG_TICK_COUNT: usize = 6;
const REL_EPS: f64 = 1e-9;

/// Generates sensible base-10 sub-decade ticks (`1, 2, 5` or `1..=9`) inside `[lo, hi]`.
fn sub_decade_ticks_base10(
    lo: f64,
    hi: f64,
    exp_lo: i64,
    exp_hi: i64,
    count: usize,
) -> Option<Vec<f64>> {
    let mut inside_125 = Vec::new();
    let mut inside_all = Vec::new();
    let mut e = exp_lo;
    while e <= exp_hi && inside_all.len() <= 64 {
        let clamped_e = e.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        let dec = 10.0_f64.powi(clamped_e);
        if dec.is_finite() && dec > 0.0 {
            for m in 1u8..=9 {
                let v = dec * f64::from(m);
                if v.is_finite() && v >= lo * (1.0 - REL_EPS) && v <= hi * (1.0 + REL_EPS) {
                    inside_all.push(v);
                    if matches!(m, 1 | 2 | 5) {
                        inside_125.push(v);
                    }
                }
            }
        }
        match e.checked_add(1) {
            Some(next) if next > e => e = next,
            _ => break,
        }
    }

    let exact_decades: Vec<f64> = (exp_lo..=exp_hi)
        .filter_map(|ex| {
            let v = 10.0_f64.powi(ex.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32);
            (v.is_finite() && v >= lo * (1.0 - REL_EPS) && v <= hi * (1.0 + REL_EPS)).then_some(v)
        })
        .collect();
    if exact_decades.len() >= count {
        return Some(exact_decades);
    }
    if inside_125.len() >= count.min(3) && inside_125.len() <= count.saturating_add(2) {
        return Some(inside_125);
    }
    if inside_all.len() >= 2 && inside_all.len() <= count.saturating_mul(2) {
        if inside_all.len() <= count.saturating_add(2) {
            return Some(inside_all);
        }
        let step = inside_all.len().div_ceil(count).max(1);
        let mut thinned: Vec<f64> = inside_all.iter().copied().step_by(step).collect();
        if let Some(&last) = inside_all.last()
            && thinned.last().is_none_or(|&t| (t - last).abs() > last * REL_EPS)
        {
            thinned.push(last);
        }
        return Some(thinned);
    }
    if inside_125.len() < 2 && inside_all.len() < 2 && hi.log10() - lo.log10() < 1.0 {
        return Some(nice_ticks(lo, hi, count));
    }
    None
}

/// Computes clean logarithmic ticks spanning `[min, max]` targeting approximately `target_count`
/// ticks. Uses sub-decade ticks (`1, 2, 5` / `1..=9`) for narrow base-10 spans and falls back to
/// overflow-safe `base^k` exponent stepping for multi-decade ranges.
pub(super) fn log_ticks_for_count(min: f64, max: f64, base: f64, target_count: usize) -> Vec<f64> {
    let b = if base.is_finite() && base > 1.0 { base } else { 10.0 };
    let lo = if min.is_finite() && min > 0.0 { min } else { 1.0 };
    let hi = if max.is_finite() && max > lo {
        max
    } else if (lo * b).is_finite() {
        lo * b
    } else {
        f64::MAX
    };
    let count = target_count.max(2);
    let log_lo = lo.log(b);
    let log_hi = hi.log(b);
    let raw_lo = log_lo.floor();
    let raw_hi = log_hi.ceil();
    let exp_lo = (if raw_lo.is_finite() { raw_lo } else { 0.0 })
        .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i64;
    let exp_hi = (if raw_hi.is_finite() { raw_hi } else { (exp_lo.saturating_add(1)) as f64 })
        .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i64;

    let max_steps = i64::try_from(count).unwrap_or(i64::MAX);
    let span = exp_hi.saturating_sub(exp_lo).max(1);

    if (b - 10.0).abs() <= REL_EPS
        && span < max_steps
        && let Some(sub) = sub_decade_ticks_base10(lo, hi, exp_lo, exp_hi, count)
    {
        return sub;
    }

    let intervals = max_steps.saturating_sub(1).max(1);
    let step = if span > intervals {
        span.saturating_add(intervals.saturating_sub(1)) / intervals
    } else {
        1
    };
    let mut out = Vec::new();
    let mut e = exp_lo;
    while e <= exp_hi && out.len() <= count.saturating_add(2) {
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
        if v.is_finite() && out.last().is_none_or(|&prev| (prev - v).abs() > 0.0) {
            out.push(v);
        } else if hi > lo {
            return nice_ticks(lo, hi, count);
        }
    }
    out
}

/// Computes clean logarithmic ticks spanning `[min, max]` using overflow-safe `i64` exponent
/// arithmetic clamped to `i32` before `powi`, with sub-decade ticks on narrow base-10 spans.
pub fn log_ticks(min: f64, max: f64, base: f64) -> Vec<f64> {
    log_ticks_for_count(min, max, base, DEFAULT_LOG_TICK_COUNT)
}
