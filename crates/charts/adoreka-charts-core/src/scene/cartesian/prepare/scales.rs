//! Y-axis scale and tick computation for Cartesian preparation.

use crate::data::YAxisSide;
use crate::math::WaterfallStep;

use super::super::super::overlays::build_y_scale;
use super::super::super::{Scale, ScaleDomain, SceneConfig, VisibleSeries};
use super::join::{compute_side_minmax, is_flat_span};

pub(super) struct YAxisInputs<'a> {
    pub(super) cfg: &'a SceneConfig,
    pub(super) visible: &'a [VisibleSeries<'a>],
    pub(super) n: usize,
    pub(super) pad_t: f64,
    pub(super) plot_h: f64,
    pub(super) is_bar: bool,
    pub(super) is_expanded: bool,
    pub(super) is_stacked_area: bool,
    pub(super) is_stacked_bar: bool,
    pub(super) is_waterfall: bool,
    pub(super) is_log_y: bool,
    pub(super) is_log_y2: bool,
    pub(super) has_left_axis: bool,
    pub(super) has_right_axis: bool,
    pub(super) y_domain: ScaleDomain,
    pub(super) y2_domain: ScaleDomain,
    pub(super) waterfall_steps: &'a [WaterfallStep],
    pub(super) pos_totals: &'a [f64],
    pub(super) neg_totals: &'a [f64],
}

pub(super) type YAxisScaleResult = (Scale, Vec<f64>, Option<(Scale, Vec<f64>)>);

#[inline]
fn safe_log_hi_floor(lo: f64) -> f64 {
    let scaled = lo * 10.0;
    if scaled.is_finite() { scaled } else { f64::MAX }
}

pub(super) fn compute_y_axes_and_ticks(
    inp: &YAxisInputs<'_>,
    value_at: &impl Fn(usize, usize) -> f64,
) -> YAxisScaleResult {
    let y_tick_count = inp.cfg.effective_y_ticks();
    if inp.has_right_axis && !inp.has_left_axis {
        let (r_min, r_max) = compute_side_minmax(
            inp.visible,
            inp.n,
            Some(YAxisSide::Right),
            inp.is_log_y2,
            inp.is_bar,
            value_at,
        );
        let (ys, ts) = build_y_scale(
            inp.cfg.y2_scale,
            inp.y2_domain,
            r_min,
            r_max,
            inp.is_bar,
            false,
            inp.pad_t,
            inp.plot_h,
            y_tick_count,
        );
        return (ys, ts.clone(), Some((ys, ts)));
    }

    let (auto_min, auto_max) = if inp.is_expanded {
        (0.0, 100.0)
    } else if inp.is_waterfall {
        let mut mn = 0.0_f64;
        let mut mx = 0.0_f64;
        let mut pos_mn = f64::INFINITY;
        for step in inp.waterfall_steps {
            for v in [step.start, step.end] {
                if v.is_finite() {
                    mn = mn.min(v);
                    mx = mx.max(v);
                    if v > 0.0 {
                        pos_mn = pos_mn.min(v);
                    }
                }
            }
        }
        if inp.is_log_y {
            let lo = if pos_mn.is_finite() { pos_mn } else { 1.0 };
            (lo, mx.max(safe_log_hi_floor(lo)))
        } else if is_flat_span(mn, mx) {
            (0.0, 10.0)
        } else {
            (mn, mx)
        }
    } else if inp.is_stacked_area || inp.is_stacked_bar {
        let mx = inp.pos_totals.iter().copied().fold(0.0_f64, f64::max);
        let mn_neg = inp.neg_totals.iter().copied().fold(0.0_f64, f64::min);
        if inp.is_log_y {
            let mut pos_min = f64::INFINITY;
            for si in 0..inp.visible.len() {
                for pos in 0..inp.n {
                    let v = value_at(si, pos);
                    if v.is_finite() && v > 0.0 && v < pos_min {
                        pos_min = v;
                    }
                }
            }
            let lo = if pos_min.is_finite() { pos_min } else { 1.0 };
            (lo, mx.max(safe_log_hi_floor(lo)))
        } else {
            let hi = if mx > 0.0 {
                mx
            } else if mn_neg < 0.0 {
                0.0
            } else {
                10.0
            };
            (mn_neg.min(0.0), hi)
        }
    } else if inp.has_right_axis {
        compute_side_minmax(
            inp.visible,
            inp.n,
            Some(YAxisSide::Left),
            inp.is_log_y,
            inp.is_bar,
            value_at,
        )
    } else {
        compute_side_minmax(inp.visible, inp.n, None, inp.is_log_y, inp.is_bar, value_at)
    };

    let (ys, ts) = build_y_scale(
        inp.cfg.y_scale,
        inp.y_domain,
        auto_min,
        auto_max,
        inp.is_bar,
        inp.is_expanded,
        inp.pad_t,
        inp.plot_h,
        y_tick_count,
    );
    let y2 = if inp.has_right_axis {
        let (r_min, r_max) = compute_side_minmax(
            inp.visible,
            inp.n,
            Some(YAxisSide::Right),
            inp.is_log_y2,
            inp.is_bar,
            value_at,
        );
        Some(build_y_scale(
            inp.cfg.y2_scale,
            inp.y2_domain,
            r_min,
            r_max,
            inp.is_bar,
            false,
            inp.pad_t,
            inp.plot_h,
            y_tick_count,
        ))
    } else {
        None
    };
    (ys, ts, y2)
}
