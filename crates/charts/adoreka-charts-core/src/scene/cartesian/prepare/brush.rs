//! Brush window slicing and adaptive/LTTB downsampling for Cartesian preparation.

use crate::data::ChartKind;
use crate::math::{lttb_downsample_by, lttb_downsample_multi};

use super::super::super::layout::compute_brush_window;
use super::super::super::{SceneConfig, VisibleSeries, resolve_downsample_cap};

pub(super) struct BrushedOrder {
    pub(super) order: Option<Vec<usize>>,
    pub(super) sorted_x: Option<Vec<f64>>,
    pub(super) base_offset: usize,
    pub(super) n: usize,
    pub(super) source_spans: Vec<(usize, usize)>,
}

pub(super) struct BrushInput<'a> {
    pub(super) visible: &'a [VisibleSeries<'a>],
    pub(super) raw_n: usize,
    pub(super) order_opt: Option<Vec<usize>>,
    pub(super) sorted_x_opt: Option<Vec<f64>>,
    pub(super) w: f64,
    pub(super) cfg: &'a SceneConfig,
    pub(super) is_stacked_area: bool,
    pub(super) is_expanded: bool,
}

pub(super) fn apply_brush_and_lttb(
    inp: BrushInput<'_>,
    raw_value_at: &impl Fn(usize, usize) -> f64,
) -> BrushedOrder {
    let (base_offset, brushed_len, remapped) = compute_brush_window(inp.raw_n, inp.cfg.brush_range);
    let mut order = inp.order_opt.map(|ord| {
        if remapped { ord[base_offset..base_offset + brushed_len].to_vec() } else { ord }
    });
    let mut sorted_x = inp
        .sorted_x_opt
        .map(|xs| if remapped { xs[base_offset..base_offset + brushed_len].to_vec() } else { xs });

    let chart_supports_auto = matches!(
        inp.cfg.kind,
        ChartKind::Line
            | ChartKind::Area
            | ChartKind::StackedArea
            | ChartKind::StackedAreaExpanded
            | ChartKind::Sparkline
    );
    let est_plot_w = (inp.w - 64.0).max(40.0);
    let mut source_spans: Vec<(usize, usize)> = Vec::new();
    let cur_len = brushed_len;

    if let Some(cap) = resolve_downsample_cap(
        inp.cfg.downsample_mode,
        inp.cfg.max_points,
        est_plot_w,
        cur_len,
        chart_supports_auto,
        3,
    ) {
        let series_count = inp.visible.len();
        let raw_idx = |pos: usize| match &order {
            Some(ord) => ord[pos],
            None => base_offset + pos,
        };
        let kept_local = if series_count <= 1 {
            lttb_downsample_by(cur_len, |pos| raw_value_at(0, raw_idx(pos)), cap)
        } else if inp.is_stacked_area || inp.is_expanded {
            lttb_downsample_by(
                cur_len,
                |pos| {
                    let idx = raw_idx(pos);
                    let mut sum = 0.0_f64;
                    let mut any = false;
                    for si in 0..series_count {
                        let v = raw_value_at(si, idx);
                        if v.is_finite() {
                            sum += v.max(0.0);
                            any = true;
                        }
                    }
                    if any { sum } else { f64::NAN }
                },
                cap,
            )
        } else {
            lttb_downsample_multi(
                cur_len,
                series_count,
                |si, pos| raw_value_at(si, raw_idx(pos)),
                cap,
            )
        };
        source_spans = kept_local.iter().map(|&k| (base_offset + k, base_offset + k)).collect();
        order = Some(kept_local.iter().map(|&k| raw_idx(k)).collect());
        if let Some(ref xs) = sorted_x {
            sorted_x = Some(kept_local.iter().map(|&k| xs[k]).collect());
        }
        let final_n = kept_local.len();
        BrushedOrder { order, sorted_x, base_offset, n: final_n, source_spans }
    } else {
        if remapped {
            source_spans = (0..cur_len).map(|k| (base_offset + k, base_offset + k)).collect();
        }
        BrushedOrder { order, sorted_x, base_offset, n: cur_len, source_spans }
    }
}
