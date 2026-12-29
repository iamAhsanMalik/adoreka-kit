//! Reactive `ChartContext`, `ChartSyncContext`, zero-clone `HoverState` / `HoverBucketState`,
//! click-to-highlight selection (`ChartSelectEvent`), interactive brush/zoom
//! (`ChartBrushEvent`), bucket-change hover callback (`ChartHoverEvent`), PNG/SVG/CSV export
//! helpers, and `use_chart()` hook.

mod actions;
mod brush_math;
mod types;

use std::collections::BTreeSet;
use std::rc::Rc;

use adoreka_charts_core::{
    Candle, CategoricalSeries, ChartKind, ChartSeries, CurveKind, DEFAULT_PALETTE,
    JoinDuplicatePolicy, NumericSeries, RendererMode, SceneIr, SceneWarning, TooltipIndicator,
    TooltipMode, XScaleKind,
};
use dioxus::prelude::*;

pub(crate) use brush_math::{
    raw_visible_len_categorical, raw_visible_len_numeric, raw_visible_len_series,
};
pub(crate) use types::{BrushAnchorState, ChartCallbacks};
pub use types::{
    ChartBrushEvent, ChartHoverEvent, ChartSelectEvent, ChartSyncContext, HoverBucketState,
    HoverState,
};

/// Reactive chart state and compiled `Rc<SceneIr>` exposed by `chart::Root` via [`use_chart`].
#[derive(Clone, Copy)]
pub struct ChartContext {
    /// Deterministic instance ID used to scope `<defs>` IDs, canvas IDs, and ARIA links.
    pub surface_id: ReadSignal<String>,
    /// Active chart geometry kind.
    pub kind: ReadSignal<ChartKind>,
    /// Active line/area curve interpolation mode.
    pub curve: ReadSignal<CurveKind>,
    /// Requested rendering backend (`Auto`, `Svg`, or `Canvas`).
    pub renderer: ReadSignal<RendererMode>,
    /// Point/bucket threshold above which `RendererMode::Auto` switches to HTML5 `Canvas2D` on wasm32.
    pub canvas_threshold: ReadSignal<usize>,
    /// Active color palette configured on `chart::Root` (empty falls back to `DEFAULT_PALETTE`).
    pub palette: ReadSignal<Vec<String>>,
    /// Reference-counted memoized `SceneIr` (cloning the `Rc` on hot paths is O(1)).
    pub scene: Memo<Rc<SceneIr>>,
    /// Reactive series input signal.
    pub series: ReadSignal<Vec<ChartSeries>>,
    /// Reactive zero-copy numeric columnar series input signal.
    pub numeric_series: ReadSignal<Vec<NumericSeries>>,
    /// Reactive columnar categorical series input signal.
    pub categorical_series: ReadSignal<Vec<CategoricalSeries>>,
    /// Reactive candlestick input signal.
    pub(crate) candles: ReadSignal<Vec<Candle>>,
    /// Active X-scale kind used for anchor resolution.
    pub(crate) x_scale: ReadSignal<XScaleKind>,
    /// Whether `join_by_label` is active.
    pub(crate) join_by_label: ReadSignal<bool>,
    /// Duplicate-label join policy.
    pub(crate) join_duplicate_policy: ReadSignal<JoinDuplicatePolicy>,
    /// Whether a `chart::Title` is currently mounted (guards `aria-labelledby` against dangling IDs).
    pub(crate) has_title: Signal<bool>,
    /// Set of series names currently toggled off via `chart::Legend`.
    pub hidden_series: Signal<BTreeSet<String>>,
    /// Bucket-only hover state (updates only when crossing bucket boundaries).
    pub hover_bucket: Signal<Option<HoverBucketState>>,
    /// High-frequency pointer coordinates `(client_x, client_y)` for `TooltipMode::Cursor`.
    pub hover_pointer: Signal<Option<(f64, f64)>>,
    /// Currently pinned/highlighted bucket index toggled by click or Enter/Space.
    pub selected_bucket: Signal<Option<usize>>,
    /// Label of the currently selected bucket for live-data re-anchoring across shifts/drains.
    pub(crate) selected_label: Signal<Option<String>>,
    /// Last selection value applied internally so external writes to `selected_bucket` take precedence.
    pub(crate) last_applied_selected: Signal<Option<usize>>,
    /// Optional callback emitted when hover changes bucket.
    pub on_hover: Option<EventHandler<Option<ChartHoverEvent>>>,
    /// Optional callback emitted whenever `selected_bucket` changes.
    pub on_select: Option<EventHandler<ChartSelectEvent>>,
    /// Whether horizontal drag-to-zoom / brush range selection is enabled.
    pub brush_enabled: ReadSignal<bool>,
    /// Active inclusive bucket zoom window `(start_idx, end_idx)` in the full dataset.
    pub brush_range: Signal<Option<(usize, usize)>>,
    /// Persistent sorted/joined-space anchor state for the active brush window.
    pub(crate) brush_anchor: Signal<BrushAnchorState>,
    /// Last brush range applied internally so external writes to `brush_range` take precedence.
    pub(crate) last_applied_brush: Signal<Option<(usize, usize)>>,
    /// Transient drag preview `(start_vx, cur_vx)` in viewBox pixels while brushing.
    pub brush_preview: Signal<Option<(f64, f64)>>,
    /// Optional callback emitted whenever `brush_range` changes.
    pub on_brush: Option<EventHandler<ChartBrushEvent>>,
    /// Live `CopyValue` callback slots synced on every `chart::Root` render.
    pub(crate) callbacks: ChartCallbacks,
    /// Active tooltip positioning mode (`Cursor`, `Pinned`, `Inline`, or `Off`).
    pub tooltip_mode: ReadSignal<TooltipMode>,
    /// Tooltip swatch indicator shape (`Dot`, `Line`, or `Dashed`).
    pub tooltip_indicator: ReadSignal<TooltipIndicator>,
    /// Whether multi-series tooltips display a summed total footer row.
    pub show_tooltip_total: ReadSignal<bool>,
    /// Whether tooltip header category labels are hidden.
    pub hide_tooltip_label: ReadSignal<bool>,
    /// Whether idle peak callout annotations are rendered.
    pub show_callouts: ReadSignal<bool>,
    /// Optional ancestor `chart::SyncGroup` context.
    pub sync: Option<ChartSyncContext>,
}

impl ChartContext {
    /// Returns the DOM ID for `chart::Title` linked by `aria-labelledby`.
    pub fn title_element_id(&self) -> String {
        format!("dx-chart-title-{}", self.surface_id.read())
    }

    /// Returns the DOM ID for the visually-hidden accessible data table (`aria-describedby`).
    pub fn a11y_table_element_id(&self) -> String {
        format!("dx-chart-table-{}", self.surface_id.read())
    }

    /// Returns the DOM ID for the HTML5 `<canvas>` backing element.
    pub fn canvas_element_id(&self) -> String {
        format!("dx-chart-canvas-{}", self.surface_id.read())
    }

    /// Resolves the active palette color at index `idx`, falling back to `DEFAULT_PALETTE`.
    pub fn palette_color(&self, idx: usize) -> String {
        let pal = self.palette.read();
        if pal.is_empty() {
            DEFAULT_PALETTE[idx % DEFAULT_PALETTE.len()].to_string()
        } else {
            pal[idx % pal.len()].clone()
        }
    }

    /// Resolves the active renderer (`"canvas"` on wasm32 when the `canvas` feature is enabled
    /// and `adoreka_charts_core::should_use_canvas` returns `true`; `"svg"` everywhere else
    /// including SSR, Desktop, and Blitz).
    pub fn active_renderer(&self) -> &'static str {
        #[cfg(all(target_arch = "wasm32", feature = "canvas"))]
        {
            let mode = *self.renderer.read();
            let threshold = *self.canvas_threshold.read();
            if adoreka_charts_core::should_use_canvas(mode, self.scene.read().as_ref(), threshold) {
                "canvas"
            } else {
                "svg"
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "canvas")))]
        {
            let _ = (&self.renderer, &self.canvas_threshold);
            "svg"
        }
    }

    /// Returns `true` when `selected_bucket` points to a valid bucket in the current scene.
    pub fn has_valid_selection(&self) -> bool {
        match *self.selected_bucket.read() {
            Some(idx) => idx < self.scene.read().hit_buckets.len(),
            None => false,
        }
    }

    /// Toggles series visibility while guaranteeing at least one series remains visible.
    pub fn toggle_series(&mut self, name: &str) {
        let current_names: BTreeSet<String> = {
            let num = self.numeric_series.read();
            if num.is_empty() {
                let cat = self.categorical_series.read();
                if cat.is_empty() {
                    self.series.read().iter().map(|s| s.name.clone()).collect()
                } else {
                    cat.iter().map(|s| s.name().to_string()).collect()
                }
            } else {
                num.iter().map(|s| s.name().to_string()).collect()
            }
        };
        let mut hidden = self.hidden_series.write();
        if hidden.contains(name) {
            hidden.remove(name);
        } else {
            let visible_count = current_names.iter().filter(|n| !hidden.contains(*n)).count();
            if visible_count > 1 {
                hidden.insert(name.to_string());
            }
        }
    }

    /// Toggles selection of `idx` (clicking an already-selected bucket clears selection).
    pub fn toggle_select_bucket(&mut self, idx: usize) {
        let next = if *self.selected_bucket.peek() == Some(idx) { None } else { Some(idx) };
        self.select_bucket(next);
    }

    /// Returns non-fatal scene compilation diagnostics (e.g., `XScaleFallback`,
    /// `DuplicateJoinedLabel`).
    #[must_use]
    pub fn warnings(&self) -> Vec<SceneWarning> {
        self.scene.read().warnings.clone()
    }

    /// Programmatically selects or clears a highlighted bucket and notifies `on_select`.
    pub fn select_bucket(&mut self, next: Option<usize>) {
        let clamped = next.filter(|&i| i < self.scene.peek().hit_buckets.len());
        if *self.selected_bucket.peek() == clamped {
            return;
        }
        let label =
            clamped.and_then(|i| self.scene.peek().hit_buckets.get(i).map(|b| b.label.clone()));
        self.last_applied_selected.set(clamped);
        self.selected_bucket.set(clamped);
        self.selected_label.set(label.clone());
        ChartCallbacks::call(
            self.callbacks.select,
            ChartSelectEvent { bucket_idx: clamped, label },
        );
    }

    /// Clears any active bucket selection.
    pub fn clear_selection(&mut self) {
        self.select_bucket(None);
    }
}

/// Escape-hatch hook to read or control the nearest ancestor `chart::Root`.
pub fn use_chart() -> ChartContext {
    use_context::<ChartContext>()
}
