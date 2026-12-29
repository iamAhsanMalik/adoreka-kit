//! Value types and event payloads for `chart::context`.

use adoreka_charts_core::{BrushAnchor, SceneWarning};
use dioxus::prelude::*;

/// Non-reactive `CopyValue` slots holding the latest `EventHandler` props from `chart::Root`
/// so effects and event callbacks never invoke stale closures captured at mount.
#[derive(Clone, Copy)]
pub(crate) struct ChartCallbacks {
    pub(crate) hover: CopyValue<Option<EventHandler<Option<ChartHoverEvent>>>>,
    pub(crate) select: CopyValue<Option<EventHandler<ChartSelectEvent>>>,
    pub(crate) brush: CopyValue<Option<EventHandler<ChartBrushEvent>>>,
    pub(crate) warnings: CopyValue<Option<EventHandler<Vec<SceneWarning>>>>,
}

impl ChartCallbacks {
    pub(crate) fn call<T: 'static>(slot: CopyValue<Option<EventHandler<T>>>, value: T) {
        // Copy out the handler before invoking so a synchronous re-render calling `slot.set`
        // never conflicts with an active generational-box borrow.
        let cb = slot.try_peek().ok().and_then(|g| *g);
        if let Some(cb) = cb {
            cb.call(value);
        }
    }
}

/// Explicit state machine for live brush/zoom anchor tracking so evenly-indexed
/// `NumericSeries` (`x == None`, where anchor is `None`) still clears cleanly on shrink
/// and invalid/OOB controlled ranges are rejected immediately.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum BrushAnchorState {
    Unset,
    PendingCapture,
    Captured(Option<BrushAnchor>),
}

/// Zero-clone active bucket identity without high-frequency pointer coordinates (`Copy`).
/// Splitting bucket identity from pointer coordinates prevents 1px mousemove inside the same
/// bucket from re-rendering `ChartHoverOverlay` or recomputing tooltip analytics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoverBucketState {
    /// Index into `SceneIr::hit_buckets`.
    pub bucket_idx: usize,
    /// `true` when triggered from a sibling chart via `chart::SyncGroup`.
    pub is_synced: bool,
    /// `true` when derived from a pinned click/keyboard selection rather than live pointer hover.
    pub is_selected: bool,
    /// `true` when initiated by keyboard navigation (drives polite ARIA live announcements).
    pub is_keyboard: bool,
}

/// Zero-clone active pointer, keyboard, or pinned-selection hover snapshot (`Copy`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoverState {
    /// Index into `SceneIr::hit_buckets`.
    pub bucket_idx: usize,
    /// Pointer or projected anchor X coordinate in viewport pixels.
    pub client_x: f64,
    /// Pointer or projected anchor Y coordinate in viewport pixels.
    pub client_y: f64,
    /// `true` when triggered from a sibling chart via `chart::SyncGroup`.
    pub is_synced: bool,
    /// `true` when derived from a pinned click/keyboard selection rather than live pointer hover.
    pub is_selected: bool,
}

/// Event payload emitted when hover enters a different chart bucket (not on every pixel).
#[derive(Debug, Clone, PartialEq)]
pub struct ChartHoverEvent {
    /// Index into `SceneIr::hit_buckets`.
    pub bucket_idx: usize,
    /// Category or timestamp label of the hovered bucket.
    pub label: String,
    /// `true` when initiated by keyboard navigation.
    pub is_keyboard: bool,
}

/// Event payload emitted when a user clicks or presses Enter/Space on a chart data bucket.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartSelectEvent {
    /// Selected bucket index in `SceneIr::hit_buckets`, or `None` when cleared.
    pub bucket_idx: Option<usize>,
    /// Category or timestamp label of the selected bucket, or `None` when cleared.
    pub label: Option<String>,
}

/// Event payload emitted when a user drags a horizontal zoom/brush window or resets zoom.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartBrushEvent {
    /// Inclusive `(start_idx, end_idx)` window in the full dataset, or `None` when zoom is reset.
    pub range: Option<(usize, usize)>,
    /// Label of the first visible bucket in the brushed window.
    pub start_label: Option<String>,
    /// Label of the last visible bucket in the brushed window.
    pub end_label: Option<String>,
}

/// Shared cross-chart hover synchronization state provided by `chart::SyncGroup`.
#[derive(Clone, Copy)]
pub struct ChartSyncContext {
    /// Shared active bucket label across sibling charts.
    pub active_label: Signal<Option<String>>,
    /// Whether cross-chart hover synchronization is currently enabled.
    pub enabled: ReadSignal<bool>,
}
