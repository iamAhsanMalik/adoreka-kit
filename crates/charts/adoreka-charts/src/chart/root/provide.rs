//! Context provisioning and reconcile-effect registration for `chart::Root`.

use dioxus::prelude::*;

use super::{reconcile, scene_build};
use crate::chart::context::{
    BrushAnchorState, ChartBrushEvent, ChartCallbacks, ChartContext, ChartHoverEvent,
    ChartSelectEvent, ChartSyncContext, HoverBucketState,
};
use adoreka_charts_core::{ChartKind, RendererMode, SceneWarning, TooltipIndicator, TooltipMode};

/// Bundles memo compilation, reconcile effect registration, and `ChartContext` provisioning.
// Cohesive context-setup helper extracted from `chart::Root` to keep component body concise.
#[allow(clippy::too_many_arguments)]
pub(super) fn provide_root_ctx(
    surface_id: Signal<String>,
    inputs: &scene_build::SceneInputs,
    renderer: ReadSignal<RendererMode>,
    canvas_threshold: ReadSignal<usize>,
    has_title: Signal<bool>,
    hover_bucket: Signal<Option<HoverBucketState>>,
    hover_pointer: Signal<Option<(f64, f64)>>,
    selected_sig: Signal<Option<usize>>,
    selected_label: Signal<Option<String>>,
    last_applied_selected: Signal<Option<usize>>,
    on_hover: Option<EventHandler<Option<ChartHoverEvent>>>,
    on_select: Option<EventHandler<ChartSelectEvent>>,
    brush_enabled: ReadSignal<bool>,
    brush_anchor: Signal<BrushAnchorState>,
    last_applied_brush: Signal<Option<(usize, usize)>>,
    brush_preview: Signal<Option<(f64, f64)>>,
    on_brush: Option<EventHandler<ChartBrushEvent>>,
    tooltip_mode: ReadSignal<TooltipMode>,
    tooltip_indicator: ReadSignal<TooltipIndicator>,
    show_tooltip_total: ReadSignal<bool>,
    hide_tooltip_label: ReadSignal<bool>,
    show_callouts: ReadSignal<bool>,
    sync: Option<ChartSyncContext>,
    prev_kind: Signal<ChartKind>,
    prev_warnings: Signal<Vec<SceneWarning>>,
    on_warnings: Option<EventHandler<Vec<SceneWarning>>>,
) -> ChartContext {
    let inputs = *inputs;
    // Sync latest `EventHandler` props into non-reactive `CopyValue` slots on every render
    // so `use_effect` and context callbacks never invoke stale closures captured at mount.
    let mut on_hover_slot = use_hook(|| CopyValue::new(on_hover));
    let mut on_select_slot = use_hook(|| CopyValue::new(on_select));
    let mut on_brush_slot = use_hook(|| CopyValue::new(on_brush));
    let mut on_warnings_slot = use_hook(|| CopyValue::new(on_warnings));
    on_hover_slot.set(on_hover);
    on_select_slot.set(on_select);
    on_brush_slot.set(on_brush);
    on_warnings_slot.set(on_warnings);
    let callbacks = ChartCallbacks {
        hover: on_hover_slot,
        select: on_select_slot,
        brush: on_brush_slot,
        warnings: on_warnings_slot,
    };

    // Suppress stale brush ranges during a `kind` switch so `scene` builds once with `None`
    // rather than rebuilding first with the previous kind's brush and again after reconcile clears it.
    let eff_brush = use_memo(move || {
        let cur_kind = *inputs.kind.read();
        let raw_brush = *inputs.brush_sig.read();
        if *prev_kind.peek() == cur_kind { raw_brush } else { None }
    });
    let scene = use_memo(move || inputs.build_scene(eff_brush));
    let mut reconcile_handles = reconcile::ReconcileHandles {
        kind: inputs.kind,
        x_scale: inputs.x_scale,
        join_by_label: inputs.join_by_label,
        join_duplicate_policy: inputs.join_duplicate_policy,
        series: inputs.series,
        numeric_series: inputs.numeric_series,
        categorical_series: inputs.categorical_series,
        candles: inputs.candles,
        hidden_sig: inputs.hidden_sig,
        scene,
        prev_kind,
        prev_warnings,
        hover_bucket,
        hover_pointer,
        selected_sig,
        selected_label,
        last_applied_selected,
        brush_sig: inputs.brush_sig,
        brush_anchor,
        last_applied_brush,
        brush_preview,
        callbacks,
    };
    use_effect(move || {
        reconcile_handles.run_step();
    });
    use_context_provider(|| ChartContext {
        surface_id: surface_id.into(),
        kind: inputs.kind,
        curve: inputs.curve,
        renderer,
        canvas_threshold,
        palette: inputs.palette,
        scene,
        series: inputs.series,
        numeric_series: inputs.numeric_series,
        categorical_series: inputs.categorical_series,
        candles: inputs.candles,
        x_scale: inputs.x_scale,
        join_by_label: inputs.join_by_label,
        join_duplicate_policy: inputs.join_duplicate_policy,
        has_title,
        hidden_series: inputs.hidden_sig,
        hover_bucket,
        hover_pointer,
        selected_bucket: selected_sig,
        selected_label,
        last_applied_selected,
        on_hover: on_hover
            .map(|_| EventHandler::new(move |e| ChartCallbacks::call(on_hover_slot, e))),
        on_select: on_select
            .map(|_| EventHandler::new(move |e| ChartCallbacks::call(on_select_slot, e))),
        brush_enabled,
        brush_range: inputs.brush_sig,
        brush_anchor,
        last_applied_brush,
        brush_preview,
        on_brush: on_brush
            .map(|_| EventHandler::new(move |e| ChartCallbacks::call(on_brush_slot, e))),
        callbacks,
        tooltip_mode,
        tooltip_indicator,
        show_tooltip_total,
        hide_tooltip_label,
        show_callouts,
        sync,
    })
}
