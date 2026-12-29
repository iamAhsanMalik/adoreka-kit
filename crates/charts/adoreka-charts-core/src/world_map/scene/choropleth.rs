//! Choropleth intensity normalization (`Linear`, `Log`, `Quantile`, `Diverging`), semantic
//! sign classification ([`ChoroplethTone`]), and legend break calculation.

use super::{ChoroplethScale, ChoroplethTone};

/// Output of choropleth normalization: `(intensities, tones, legend_breaks, is_diverging)`.
pub(super) type ChoroplethResult = (Vec<f64>, Vec<ChoroplethTone>, Vec<f64>, bool);

fn assign_tones(country_val_by_idx: &[Option<f64>]) -> (Vec<ChoroplethTone>, bool, bool, bool) {
    let mut tones = Vec::with_capacity(country_val_by_idx.len());
    let mut has_pos = false;
    let mut has_neg = false;
    let mut has_zero = false;
    for val_opt in country_val_by_idx {
        match val_opt.filter(|v| v.is_finite()) {
            Some(v) if v > 0.0 => {
                has_pos = true;
                tones.push(ChoroplethTone::Positive);
            }
            Some(v) if v < 0.0 => {
                has_neg = true;
                tones.push(ChoroplethTone::Negative);
            }
            Some(_) => {
                has_zero = true;
                tones.push(ChoroplethTone::Neutral);
            }
            None => tones.push(ChoroplethTone::None),
        }
    }
    (tones, has_pos, has_neg, has_zero)
}

fn compute_diverging_linear(
    country_val_by_idx: &[Option<f64>],
    intensities: &mut [f64],
) -> Vec<f64> {
    let max_abs = country_val_by_idx
        .iter()
        .copied()
        .flatten()
        .filter(|v| v.is_finite())
        .map(f64::abs)
        .fold(0.0_f64, f64::max);
    if max_abs <= 0.0 {
        return vec![0.0];
    }
    for (slot, val_opt) in intensities.iter_mut().zip(country_val_by_idx.iter()) {
        if let Some(v) = val_opt.filter(|v| v.is_finite() && *v != 0.0) {
            *slot = (v.abs() / max_abs).clamp(0.12, 1.0);
        }
    }
    vec![-max_abs, -max_abs * 0.5, 0.0, max_abs * 0.5, max_abs]
}

fn compute_positive_linear(
    country_val_by_idx: &[Option<f64>],
    intensities: &mut [f64],
    pos_vals: &[f64],
) -> Vec<f64> {
    let min_pos = pos_vals[0];
    let max_pos = pos_vals[pos_vals.len() - 1];
    let uniform = (max_pos - min_pos).abs() <= f64::EPSILON * max_pos * 16.0;
    for (slot, val_opt) in intensities.iter_mut().zip(country_val_by_idx.iter()) {
        if let Some(v) = val_opt.filter(|v| v.is_finite() && *v > 0.0) {
            *slot = (v / max_pos).clamp(0.12, 1.0);
        }
    }
    if uniform {
        vec![max_pos]
    } else {
        (0..5).map(|i| min_pos + (max_pos - min_pos) * (f64::from(i) / 4.0)).collect()
    }
}

fn compute_positive_log(
    country_val_by_idx: &[Option<f64>],
    intensities: &mut [f64],
    pos_vals: &[f64],
) -> Vec<f64> {
    let min_pos = pos_vals[0];
    let max_pos = pos_vals[pos_vals.len() - 1];
    let uniform = (max_pos - min_pos).abs() <= f64::EPSILON * max_pos * 16.0;
    let lo = min_pos.ln();
    let hi = max_pos.ln();
    let span = hi - lo;
    for (slot, val_opt) in intensities.iter_mut().zip(country_val_by_idx.iter()) {
        if let Some(v) = val_opt.filter(|v| v.is_finite() && *v > 0.0) {
            if uniform || !span.is_finite() || span.abs() <= 1e-12 {
                *slot = 1.0;
            } else {
                let t = ((v.ln() - lo) / span).clamp(0.0, 1.0);
                *slot = 0.12 + t * 0.88;
            }
        }
    }
    if uniform {
        vec![max_pos]
    } else {
        (0..5)
            .map(|i| match i {
                0 => min_pos,
                4 => max_pos,
                _ => (lo + span * (f64::from(i) / 4.0)).exp(),
            })
            .collect()
    }
}

fn rank_magnitude_quantile(sorted_mags: &[f64], mag: f64) -> f64 {
    let n = sorted_mags.len();
    if n <= 1 {
        return 1.0;
    }
    let min_m = sorted_mags[0];
    let max_m = sorted_mags[n - 1];
    if (max_m - min_m).abs() <= f64::EPSILON * max_m * 16.0 {
        return 1.0;
    }
    let first = sorted_mags.partition_point(|&x| x < mag);
    let after = sorted_mags.partition_point(|&x| x <= mag);
    let avg_rank = (first + after.saturating_sub(1)) as f64 * 0.5;
    0.12 + (avg_rank / (n - 1) as f64).clamp(0.0, 1.0) * 0.88
}

/// Computes normalized choropleth intensities in `[0.0, 1.0]`, semantic [`ChoroplethTone`]
/// values, legend break stops, and whether the scale is diverging.
pub(super) fn compute_choropleth_scale(
    country_val_by_idx: &[Option<f64>],
    scale: ChoroplethScale,
) -> ChoroplethResult {
    let mut intensities = vec![0.0_f64; country_val_by_idx.len()];
    let (tones, has_pos, has_neg, has_zero) = assign_tones(country_val_by_idx);
    if !has_pos && !has_neg {
        let breaks = if has_zero { vec![0.0] } else { Vec::new() };
        return (intensities, tones, breaks, false);
    }

    let mut pos_vals: Vec<f64> = country_val_by_idx
        .iter()
        .copied()
        .flatten()
        .filter(|&v| v.is_finite() && v > 0.0)
        .collect();
    pos_vals.sort_by(f64::total_cmp);

    match scale {
        ChoroplethScale::Diverging => {
            let breaks = compute_diverging_linear(country_val_by_idx, &mut intensities);
            (intensities, tones, breaks, true)
        }
        ChoroplethScale::Linear => {
            if has_neg {
                let breaks = compute_diverging_linear(country_val_by_idx, &mut intensities);
                (intensities, tones, breaks, true)
            } else {
                let breaks =
                    compute_positive_linear(country_val_by_idx, &mut intensities, &pos_vals);
                (intensities, tones, breaks, false)
            }
        }
        ChoroplethScale::Log => {
            if pos_vals.is_empty() {
                return (intensities, tones, Vec::new(), false);
            }
            let breaks = compute_positive_log(country_val_by_idx, &mut intensities, &pos_vals);
            (intensities, tones, breaks, false)
        }
        ChoroplethScale::Quantile => {
            let mut neg_mags: Vec<f64> = country_val_by_idx
                .iter()
                .copied()
                .flatten()
                .filter(|&v| v.is_finite() && v < 0.0)
                .map(f64::abs)
                .collect();
            neg_mags.sort_by(f64::total_cmp);
            for (slot, val_opt) in intensities.iter_mut().zip(country_val_by_idx.iter()) {
                match val_opt.filter(|v| v.is_finite()) {
                    Some(v) if v > 0.0 => *slot = rank_magnitude_quantile(&pos_vals, v),
                    Some(v) if v < 0.0 => *slot = rank_magnitude_quantile(&neg_mags, v.abs()),
                    _ => {}
                }
            }
            if has_neg {
                let neg_max = neg_mags.last().copied().unwrap_or(0.0);
                let pos_max = pos_vals.last().copied().unwrap_or(0.0);
                let max_abs = neg_max.max(pos_max);
                let breaks = vec![-max_abs, -max_abs * 0.5, 0.0, max_abs * 0.5, max_abs];
                (intensities, tones, breaks, true)
            } else {
                let n = pos_vals.len();
                let min_pos = pos_vals[0];
                let max_pos = pos_vals[n - 1];
                let uniform = (max_pos - min_pos).abs() <= f64::EPSILON * max_pos * 16.0;
                let breaks = if uniform {
                    vec![max_pos]
                } else {
                    (0..5).map(|i| pos_vals[((n - 1) * i) / 4]).collect()
                };
                (intensities, tones, breaks, false)
            }
        }
    }
}
