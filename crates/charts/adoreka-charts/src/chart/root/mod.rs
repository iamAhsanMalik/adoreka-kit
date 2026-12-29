//! `chart::Root` and `chart::SyncGroup` — owns reactive `use_memo` `Rc<SceneIr>`,
//! direct columnar series inputs (`numeric_series`, `categorical_series`), controlled or
//! uncontrolled selection/brush/hidden state, optional `ResizeObserver` responsive sizing,
//! deterministic hydration-safe instance IDs, and bucket-isolated hover state.

mod provide;
mod reconcile;
mod reconcile_math;
mod resize;
mod scene_build;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use adoreka_charts_core::{
    Candle, CandleStyle, CategoricalSeries, ChartKind, ChartSeries, CurveKind, DownsampleMode,
    JoinDuplicatePolicy, NumericSeries, ReferenceBand, ReferenceLine, RendererMode, ScaleDomain,
    SceneWarning, TooltipIndicator, TooltipMode, ValueFormatter, XScaleKind, YScaleKind,
};
use dioxus::prelude::*;

use crate::chart::context::{
    BrushAnchorState, ChartBrushEvent, ChartHoverEvent, ChartSelectEvent, ChartSyncContext,
    HoverBucketState,
};

/// Synchronizes hover highlights across multiple sibling `chart::Root` instances.
#[component]
pub fn SyncGroup(
    #[props(default = true)] enabled: ReadSignal<bool>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut active_label = use_signal(|| None::<String>);
    use_effect(move || {
        if !*enabled.read() && active_label.peek().is_some() {
            active_label.set(None);
        }
    });
    use_context_provider(|| ChartSyncContext { active_label, enabled });
    rsx! {
        div {
            "data-chart-sync-group": "",
            "data-sync-enabled": if *enabled.read() { "true" } else { "false" },
            ..attributes,
            {children}
        }
    }
}

/// Headless root container for any chart. Compiles `Rc<SceneIr>` inside `use_memo` driven
/// directly by `ReadSignal` props so pointer hover and keyboard navigation never recompute or
/// deep-clone chart geometry.
// Root exposes the full declarative chart API; extracting a builder keeps `Root` readable.
#[component]
pub fn Root(
    /// Optional explicit instance ID used to scope `<defs>` IDs, `<canvas>` IDs, and ARIA links.
    /// Defaults to the deterministic Dioxus `ScopeId` for hydration-safe SSR/WASM parity.
    #[props(default)]
    id: Option<String>,
    #[props(default)] kind: ReadSignal<ChartKind>,
    #[props(default)] renderer: ReadSignal<RendererMode>,
    #[props(default = 1500usize)] canvas_threshold: ReadSignal<usize>,
    #[props(default)] curve: ReadSignal<CurveKind>,
    #[props(default)] series: ReadSignal<Vec<ChartSeries>>,
    #[props(default)] numeric_series: ReadSignal<Vec<NumericSeries>>,
    #[props(default)] categorical_series: ReadSignal<Vec<CategoricalSeries>>,
    #[props(default)] candles: ReadSignal<Vec<Candle>>,
    #[props(default)] candle_style: ReadSignal<CandleStyle>,
    #[props(default)] candle_volumes: ReadSignal<Vec<f64>>,
    #[props(default)] waterfall_totals: ReadSignal<Vec<usize>>,
    #[props(default)] palette: ReadSignal<Vec<String>>,
    #[props(default = 560.0)] width: ReadSignal<f64>,
    #[props(default = 240.0)] height: ReadSignal<f64>,
    /// When `true` on `wasm32` (with `canvas` feature), observes the container via
    /// `ResizeObserver` and adapts logical chart width automatically.
    #[props(default = false)]
    responsive: ReadSignal<bool>,
    #[props(default = true)] show_grid: ReadSignal<bool>,
    #[props(default = true)] show_axes: ReadSignal<bool>,
    #[props(default = true)] show_values: ReadSignal<bool>,
    #[props(default = false)] show_dots: ReadSignal<bool>,
    #[props(default = true)] show_callouts: ReadSignal<bool>,
    #[props(default = 0.62)] inner_radius: ReadSignal<f64>,
    #[props(default)] center_label: ReadSignal<String>,
    #[props(default)] center_sublabel: ReadSignal<String>,
    #[props(default = true)] radial_semi: ReadSignal<bool>,
    #[props(default)] max_points: ReadSignal<Option<usize>>,
    #[props(default)] downsample_mode: ReadSignal<DownsampleMode>,
    #[props(default)] x_scale: ReadSignal<XScaleKind>,
    #[props(default)] x_domain: ReadSignal<ScaleDomain>,
    #[props(default)] x_formatter: ReadSignal<Option<ValueFormatter>>,
    #[props(default)] y_scale: ReadSignal<YScaleKind>,
    #[props(default)] y_domain: ReadSignal<ScaleDomain>,
    #[props(default = 4usize)] y_tick_count: ReadSignal<usize>,
    #[props(default)] y_formatter: ReadSignal<Option<ValueFormatter>>,
    #[props(default)] y2_scale: ReadSignal<YScaleKind>,
    #[props(default)] y2_domain: ReadSignal<ScaleDomain>,
    #[props(default)] y2_formatter: ReadSignal<Option<ValueFormatter>>,
    /// Optional title displayed below the X-axis.
    #[props(default)]
    x_axis_title: ReadSignal<Option<String>>,
    /// Optional title displayed above the primary (left) Y-axis.
    #[props(default)]
    y_axis_title: ReadSignal<Option<String>>,
    /// Optional title displayed above the secondary (right) Y-axis.
    #[props(default)]
    y2_axis_title: ReadSignal<Option<String>>,
    #[props(default)] reference_lines: ReadSignal<Vec<ReferenceLine>>,
    #[props(default)] reference_bands: ReadSignal<Vec<ReferenceBand>>,
    #[props(default = false)] join_by_label: ReadSignal<bool>,
    #[props(default)] join_duplicate_policy: ReadSignal<JoinDuplicatePolicy>,
    #[props(default = false)] brush_enabled: ReadSignal<bool>,
    /// Optional controlled hidden-series signal (captured at mount; switching `Some`/`None`
    /// after mount is ignored).
    #[props(default)]
    hidden_series: Option<Signal<BTreeSet<String>>>,
    /// Optional controlled selected-bucket signal (captured at mount; switching `Some`/`None`
    /// after mount is ignored).
    #[props(default)]
    selected_bucket: Option<Signal<Option<usize>>>,
    /// Optional controlled brush-range signal (captured at mount; switching `Some`/`None`
    /// after mount is ignored).
    #[props(default)]
    brush_range: Option<Signal<Option<(usize, usize)>>>,
    /// Callback emitted when hover moves to a different bucket (not on every pixel).
    #[props(default)]
    on_hover: Option<EventHandler<Option<ChartHoverEvent>>>,
    #[props(default)] on_select: Option<EventHandler<ChartSelectEvent>>,
    #[props(default)] on_brush: Option<EventHandler<ChartBrushEvent>>,
    /// Optional callback emitted whenever `SceneIr::warnings` changes (e.g., `XScaleFallback`
    /// or `DuplicateJoinedLabel`).
    #[props(default)]
    on_warnings: Option<EventHandler<Vec<SceneWarning>>>,
    #[props(default)] tooltip_mode: ReadSignal<TooltipMode>,
    #[props(default)] tooltip_indicator: ReadSignal<TooltipIndicator>,
    #[props(default = true)] show_tooltip_total: ReadSignal<bool>,
    #[props(default = false)] hide_tooltip_label: ReadSignal<bool>,
    #[props(default)] class: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let resolved_id =
        use_hook(|| id.unwrap_or_else(|| crate::viewbox::deterministic_scope_id('s')));
    let surface_id = use_signal(|| resolved_id.clone());
    let local_hidden = use_signal(BTreeSet::<String>::new);
    let hidden_sig = hidden_series.unwrap_or(local_hidden);
    let hover_bucket = use_signal(|| None::<HoverBucketState>);
    let hover_pointer = use_signal(|| None::<(f64, f64)>);
    let local_selected = use_signal(|| None::<usize>);
    let selected_sig = selected_bucket.unwrap_or(local_selected);
    let selected_label = use_signal(|| None::<String>);
    let last_applied_selected = use_signal(|| *selected_sig.peek());
    let local_brush = use_signal(|| None::<(usize, usize)>);
    let brush_sig = brush_range.unwrap_or(local_brush);
    let brush_anchor = use_signal(|| BrushAnchorState::Unset);
    let last_applied_brush = use_signal(|| *brush_sig.peek());
    let prev_warnings = use_signal(Vec::<SceneWarning>::new);
    let brush_preview = use_signal(|| None::<(f64, f64)>);
    let has_title = use_signal(|| false);
    let prev_kind = use_signal(|| *kind.peek());
    let sync = try_use_context::<ChartSyncContext>();

    let measured_width = resize::use_responsive_width(&resolved_id, responsive);
    let inputs = scene_build::SceneInputs {
        kind,
        curve,
        width,
        height,
        responsive,
        measured_width,
        show_grid,
        show_axes,
        show_values,
        show_dots,
        inner_radius,
        center_label,
        center_sublabel,
        radial_semi,
        max_points,
        downsample_mode,
        palette,
        x_scale,
        x_domain,
        x_formatter,
        brush_sig,
        y_scale,
        y_domain,
        y_tick_count,
        y_formatter,
        y2_scale,
        y2_domain,
        y2_formatter,
        x_axis_title,
        y_axis_title,
        y2_axis_title,
        reference_lines,
        reference_bands,
        join_by_label,
        join_duplicate_policy,
        candle_style,
        candle_volumes,
        waterfall_totals,
        series,
        numeric_series,
        categorical_series,
        candles,
        hidden_sig,
    };
    let ctx = provide::provide_root_ctx(
        surface_id,
        &inputs,
        renderer,
        canvas_threshold,
        has_title,
        hover_bucket,
        hover_pointer,
        selected_sig,
        selected_label,
        last_applied_selected,
        on_hover,
        on_select,
        brush_enabled,
        brush_anchor,
        last_applied_brush,
        brush_preview,
        on_brush,
        tooltip_mode,
        tooltip_indicator,
        show_tooltip_total,
        hide_tooltip_label,
        show_callouts,
        sync,
        prev_kind,
        prev_warnings,
        on_warnings,
    );

    let renderer_label = ctx.active_renderer();
    let has_selection = ctx.has_valid_selection();
    let is_zoomed = brush_sig.read().is_some();
    let fig_id = format!("dx-chart-fig-{}", surface_id.read());

    rsx! {
        figure {
            id: "{fig_id}",
            class: "{class}",
            style: "position:relative;",
            "data-chart": "",
            "data-kind": kind.read().as_str(),
            "data-renderer": renderer_label,
            "data-curve": curve.read().as_str(),
            "data-tooltip-mode": tooltip_mode.read().as_str(),
            "data-has-selection": if has_selection { "true" } else { "false" },
            "data-zoomed": if is_zoomed { "true" } else { "false" },
            ..attributes,
            {children}
        }
    }
}
