//! Scene configuration builder extracted from [`super::Root`] for readability and modularity.

use std::collections::BTreeSet;
use std::rc::Rc;

use adoreka_charts_core::{
    Candle, CandleStyle, CategoricalSeries, ChartData, ChartKind, ChartSeries, CurveKind,
    DEFAULT_PALETTE, DownsampleMode, JoinDuplicatePolicy, NumericSeries, ReferenceBand,
    ReferenceLine, ScaleDomain, SceneConfig, SceneIr, ValueFormatter, XScaleKind, YScaleKind,
    build_chart_scene, build_chart_scene_data,
};
use dioxus::prelude::*;

#[derive(Clone, Copy)]
pub(super) struct SceneInputs {
    pub kind: ReadSignal<ChartKind>,
    pub curve: ReadSignal<CurveKind>,
    pub width: ReadSignal<f64>,
    pub height: ReadSignal<f64>,
    pub responsive: ReadSignal<bool>,
    pub measured_width: Signal<Option<f64>>,
    pub show_grid: ReadSignal<bool>,
    pub show_axes: ReadSignal<bool>,
    pub show_values: ReadSignal<bool>,
    pub show_dots: ReadSignal<bool>,
    pub inner_radius: ReadSignal<f64>,
    pub center_label: ReadSignal<String>,
    pub center_sublabel: ReadSignal<String>,
    pub radial_semi: ReadSignal<bool>,
    pub max_points: ReadSignal<Option<usize>>,
    pub downsample_mode: ReadSignal<DownsampleMode>,
    pub palette: ReadSignal<Vec<String>>,
    pub x_scale: ReadSignal<XScaleKind>,
    pub x_domain: ReadSignal<ScaleDomain>,
    pub x_formatter: ReadSignal<Option<ValueFormatter>>,
    pub brush_sig: Signal<Option<(usize, usize)>>,
    pub y_scale: ReadSignal<YScaleKind>,
    pub y_domain: ReadSignal<ScaleDomain>,
    pub y_tick_count: ReadSignal<usize>,
    pub y_formatter: ReadSignal<Option<ValueFormatter>>,
    pub y2_scale: ReadSignal<YScaleKind>,
    pub y2_domain: ReadSignal<ScaleDomain>,
    pub y2_formatter: ReadSignal<Option<ValueFormatter>>,
    pub x_axis_title: ReadSignal<Option<String>>,
    pub y_axis_title: ReadSignal<Option<String>>,
    pub y2_axis_title: ReadSignal<Option<String>>,
    pub reference_lines: ReadSignal<Vec<ReferenceLine>>,
    pub reference_bands: ReadSignal<Vec<ReferenceBand>>,
    pub join_by_label: ReadSignal<bool>,
    pub join_duplicate_policy: ReadSignal<JoinDuplicatePolicy>,
    pub candle_style: ReadSignal<CandleStyle>,
    pub candle_volumes: ReadSignal<Vec<f64>>,
    pub waterfall_totals: ReadSignal<Vec<usize>>,
    pub series: ReadSignal<Vec<ChartSeries>>,
    pub numeric_series: ReadSignal<Vec<NumericSeries>>,
    pub categorical_series: ReadSignal<Vec<CategoricalSeries>>,
    pub candles: ReadSignal<Vec<Candle>>,
    pub hidden_sig: Signal<BTreeSet<String>>,
}

impl SceneInputs {
    pub(super) fn build_scene(self, eff_brush: Memo<Option<(usize, usize)>>) -> Rc<SceneIr> {
        let pal = self.palette.read();
        let resolved_palette = if pal.is_empty() {
            DEFAULT_PALETTE.iter().map(|s| (*s).to_string()).collect::<Vec<_>>()
        } else {
            pal.clone()
        };
        let chart_kind = *self.kind.read();
        let eff_w = if *self.responsive.read() {
            (*self.measured_width.read()).unwrap_or_else(|| *self.width.read())
        } else {
            *self.width.read()
        };
        let mut cfg = SceneConfig::new(chart_kind)
            .with_curve(*self.curve.read())
            .with_size(eff_w, *self.height.read())
            .with_show_grid(*self.show_grid.read())
            .with_show_axes(*self.show_axes.read())
            .with_show_labels(*self.show_values.read())
            .with_show_dots(*self.show_dots.read())
            .with_inner_radius(*self.inner_radius.read())
            .with_center_label(self.center_label.read().clone())
            .with_center_sublabel(self.center_sublabel.read().clone())
            .with_radial_semi(*self.radial_semi.read())
            .with_max_points(*self.max_points.read())
            .with_downsample_mode(*self.downsample_mode.read())
            .with_palette(resolved_palette)
            .with_x_scale(*self.x_scale.read())
            .with_x_domain(*self.x_domain.read())
            .with_x_formatter(self.x_formatter.read().clone())
            .with_brush_range(*eff_brush.read())
            .with_y_scale(*self.y_scale.read())
            .with_y_domain(*self.y_domain.read())
            .with_y_tick_count(*self.y_tick_count.read())
            .with_y_formatter(self.y_formatter.read().clone())
            .with_y2_scale(*self.y2_scale.read())
            .with_y2_domain(*self.y2_domain.read())
            .with_y2_formatter(self.y2_formatter.read().clone())
            .with_reference_lines(self.reference_lines.read().clone())
            .with_reference_bands(self.reference_bands.read().clone())
            .with_join_by_label(*self.join_by_label.read())
            .with_join_duplicate_policy(*self.join_duplicate_policy.read())
            .with_candle_style(*self.candle_style.read())
            .with_candle_volumes(self.candle_volumes.read().clone())
            .with_waterfall_totals(self.waterfall_totals.read().iter().copied());
        if let Some(t) = self.x_axis_title.read().clone() {
            cfg = cfg.with_x_axis_title(t);
        }
        if let Some(t) = self.y_axis_title.read().clone() {
            cfg = cfg.with_y_axis_title(t);
        }
        if let Some(t) = self.y2_axis_title.read().clone() {
            cfg = cfg.with_y2_axis_title(t);
        }

        let hidden = self.hidden_sig.read();
        if chart_kind == ChartKind::Candlestick {
            return Rc::new(build_chart_scene(
                &self.series.read(),
                &self.candles.read(),
                &hidden,
                &cfg,
            ));
        }
        let num = self.numeric_series.read();
        if !num.is_empty() {
            return Rc::new(build_chart_scene_data(ChartData::NumericOwned(&num), &hidden, &cfg));
        }
        let cat = self.categorical_series.read();
        if !cat.is_empty() {
            return Rc::new(build_chart_scene_data(
                ChartData::CategoricalOwned(&cat),
                &hidden,
                &cfg,
            ));
        }
        Rc::new(build_chart_scene(&self.series.read(), &[], &hidden, &cfg))
    }
}
