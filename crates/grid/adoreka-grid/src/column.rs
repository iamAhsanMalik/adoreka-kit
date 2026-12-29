//! Column definitions, alignment, and vertical density presets for `adoreka-grid`.

use std::fmt;

use adoreka_grid_core::{Aggregate, CellValue, ColumnDef, Key};
use dioxus::prelude::Element;

/// Text projection function for sorting, filtering, and CSV export.
pub type SortKeyFn<T> = fn(&T) -> String;

/// Numeric projection function for sorting, filtering, and aggregation.
pub type SortNumFn<T> = fn(&T) -> f64;

/// Cell renderer function producing Dioxus RSX for a single row cell.
pub type CellRenderFn<T> = fn(&T) -> Element;

/// Keyed typed [`CellValue`] projection receiving `(row, column_key)`.
pub type KeyedValueFn<T> = fn(&T, &str) -> CellValue;

/// Keyed cell renderer receiving `(row, column_key)` for monomorphic rows.
pub type KeyedCellRenderFn<T> = fn(&T, &str) -> Element;

/// Keyed text projection receiving `(row, column_key)` for editing and export.
pub type KeyedTextFn<T> = fn(&T, &str) -> String;

/// Vertical row spacing preset emitted as `data-density` on [`crate::Root`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridDensity {
    /// Dense layout for high-volume dashboards (`32px` rows).
    Compact,
    /// Balanced default spacing (`40px` rows).
    #[default]
    Comfortable,
    /// Generous spacing for touch and editorial tables (`48px` rows).
    Spacious,
}

impl GridDensity {
    /// Returns the `data-density` attribute token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Comfortable => "comfortable",
            Self::Spacious => "spacious",
        }
    }

    /// Returns the recommended fixed row height in pixels for virtualization.
    pub const fn row_height_px(self) -> f64 {
        match self {
            Self::Compact => 32.0,
            Self::Comfortable => 40.0,
            Self::Spacious => 48.0,
        }
    }
}

/// Horizontal text alignment for a column header and body cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridAlign {
    /// Left-aligned (default for text columns).
    #[default]
    Left,
    /// Centered (badges, icons, short statuses).
    Center,
    /// Right-aligned (recommended for numeric/currency columns).
    Right,
}

impl GridAlign {
    /// Returns the `data-align` attribute token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}

/// Column definition shared by [`crate::Root`], compound parts, and [`crate::DataGrid`].
pub struct GridColumn<T: 'static> {
    /// Stable column identifier used for sorting, filtering, pinning, and layout persistence.
    pub key: Key,
    /// Human-readable column header label.
    pub label: Key,
    /// Cell renderer callback.
    pub render: CellRenderFn<T>,
    /// Optional keyed cell renderer overriding `render` when present.
    pub keyed_render: Option<KeyedCellRenderFn<T>>,
    /// Optional keyed typed projection for sorting, filtering, aggregation, and CSV export.
    pub keyed_value: Option<KeyedValueFn<T>>,
    /// Optional text sort/filter/export projection.
    pub sort_key: Option<SortKeyFn<T>>,
    /// Optional numeric sort/filter/aggregate projection.
    pub sort_num: Option<SortNumFn<T>>,
    /// Optional explicit CSV cell projection (takes precedence over `keyed_value`, `sort_key`, `sort_num`).
    pub csv: Option<SortKeyFn<T>>,
    /// Optional footer aggregate calculation.
    pub aggregate: Option<Aggregate>,
    /// Optional initial value extractor enabling inline editing on this column.
    pub edit_seed: Option<SortKeyFn<T>>,
    /// Optional keyed initial value extractor enabling inline editing for monomorphic rows.
    pub keyed_edit_seed: Option<KeyedTextFn<T>>,
    /// Horizontal text alignment.
    pub align: GridAlign,
    /// Optional default width in pixels.
    pub width_px: Option<f64>,
}

impl<T: 'static> Clone for GridColumn<T> {
    fn clone(&self) -> Self {
        Self {
            key: self.key.clone(),
            label: self.label.clone(),
            render: self.render,
            keyed_render: self.keyed_render,
            keyed_value: self.keyed_value,
            sort_key: self.sort_key,
            sort_num: self.sort_num,
            csv: self.csv,
            aggregate: self.aggregate,
            edit_seed: self.edit_seed,
            keyed_edit_seed: self.keyed_edit_seed,
            align: self.align,
            width_px: self.width_px,
        }
    }
}

impl<T: 'static> fmt::Debug for GridColumn<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GridColumn")
            .field("key", &self.key)
            .field("label", &self.label)
            .field("render", &"<fn>")
            .field("keyed_render", &self.keyed_render.map(|_| "<fn>"))
            .field("keyed_value", &self.keyed_value.map(|_| "<fn>"))
            .field("sort_key", &self.sort_key.map(|_| "<fn>"))
            .field("sort_num", &self.sort_num.map(|_| "<fn>"))
            .field("csv", &self.csv.map(|_| "<fn>"))
            .field("aggregate", &self.aggregate)
            .field("edit_seed", &self.edit_seed.map(|_| "<fn>"))
            .field("keyed_edit_seed", &self.keyed_edit_seed.map(|_| "<fn>"))
            .field("align", &self.align)
            .field("width_px", &self.width_px)
            .finish()
    }
}

pub(crate) fn opt_fn_addr_eq<T, R>(a: Option<fn(&T) -> R>, b: Option<fn(&T) -> R>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => std::ptr::fn_addr_eq(x, y),
        (None, None) => true,
        _ => false,
    }
}

pub(crate) fn opt_keyed_fn_addr_eq<T, R>(
    a: Option<fn(&T, &str) -> R>,
    b: Option<fn(&T, &str) -> R>,
) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => std::ptr::fn_addr_eq(x, y),
        (None, None) => true,
        _ => false,
    }
}

impl<T: 'static> PartialEq for GridColumn<T> {
    fn eq(&self, other: &Self) -> bool {
        let same_width = match (self.width_px, other.width_px) {
            (Some(a), Some(b)) => (a - b).abs() < f64::EPSILON,
            (None, None) => true,
            _ => false,
        };
        self.key == other.key
            && self.label == other.label
            && self.aggregate == other.aggregate
            && self.align == other.align
            && same_width
            && std::ptr::fn_addr_eq(self.render, other.render)
            && opt_keyed_fn_addr_eq(self.keyed_render, other.keyed_render)
            && opt_keyed_fn_addr_eq(self.keyed_value, other.keyed_value)
            && opt_fn_addr_eq(self.sort_key, other.sort_key)
            && opt_fn_addr_eq(self.sort_num, other.sort_num)
            && opt_fn_addr_eq(self.csv, other.csv)
            && opt_fn_addr_eq(self.edit_seed, other.edit_seed)
            && opt_keyed_fn_addr_eq(self.keyed_edit_seed, other.keyed_edit_seed)
    }
}

impl<T: 'static> GridColumn<T> {
    /// Creates a new column definition with a key, header label, and cell renderer.
    pub fn new(key: impl Into<Key>, label: impl Into<Key>, render: CellRenderFn<T>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            render,
            keyed_render: None,
            keyed_value: None,
            sort_key: None,
            sort_num: None,
            csv: None,
            aggregate: None,
            edit_seed: None,
            keyed_edit_seed: None,
            align: GridAlign::Left,
            width_px: None,
        }
    }

    /// Enables case-insensitive text sorting, filtering, and CSV projection.
    #[must_use]
    pub const fn sortable(mut self, proj: SortKeyFn<T>) -> Self {
        self.sort_key = Some(proj);
        self
    }

    /// Enables numeric sorting, filtering, and aggregation.
    #[must_use]
    pub const fn sortable_num(mut self, proj: SortNumFn<T>) -> Self {
        self.sort_num = Some(proj);
        self
    }

    /// Attaches an explicit CSV cell projection overriding `sort_key` and `sort_num` during export.
    #[must_use]
    pub const fn csv(mut self, proj: SortKeyFn<T>) -> Self {
        self.csv = Some(proj);
        self
    }

    /// Attaches a footer aggregate calculation over the filtered dataset.
    #[must_use]
    pub const fn aggregate(mut self, agg: Aggregate) -> Self {
        self.aggregate = Some(agg);
        self
    }

    /// Enables inline cell editing using `seed` as the initial draft value.
    #[must_use]
    pub const fn editable(mut self, seed: SortKeyFn<T>) -> Self {
        self.edit_seed = Some(seed);
        self
    }

    /// Sets horizontal alignment for the column header and cells.
    #[must_use]
    pub const fn align(mut self, align: GridAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets a default column width in pixels (ignores non-finite or non-positive values).
    #[must_use]
    pub const fn width(mut self, width_px: f64) -> Self {
        if width_px.is_finite() && width_px > 0.0 {
            self.width_px = Some(width_px);
        }
        self
    }

    /// Attaches a keyed typed projection for sorting, filtering, aggregation, and CSV export.
    #[must_use]
    pub const fn keyed_value(mut self, proj: KeyedValueFn<T>) -> Self {
        self.keyed_value = Some(proj);
        self
    }

    /// Attaches a keyed cell renderer overriding `render`.
    #[must_use]
    pub const fn keyed_render(mut self, render: KeyedCellRenderFn<T>) -> Self {
        self.keyed_render = Some(render);
        self
    }

    /// Attaches a keyed inline-edit seed extractor.
    #[must_use]
    pub const fn keyed_editable(mut self, seed: KeyedTextFn<T>) -> Self {
        self.keyed_edit_seed = Some(seed);
        self
    }

    /// Overrides the cell renderer and clears any `keyed_render`.
    #[must_use]
    pub const fn render_with(mut self, render: CellRenderFn<T>) -> Self {
        self.keyed_render = None;
        self.render = render;
        self
    }

    /// Renders a single cell using `keyed_render` if set, otherwise `render`.
    pub fn render_cell(&self, row: &T) -> Element {
        self.keyed_render.map_or_else(|| (self.render)(row), |f| f(row, self.key.as_ref()))
    }

    /// Returns the initial draft string when this column is editable.
    pub fn initial_edit_value(&self, row: &T) -> Option<String> {
        if let Some(seed) = self.edit_seed {
            Some(seed(row))
        } else {
            self.keyed_edit_seed.map(|seed| seed(row, self.key.as_ref()))
        }
    }

    /// Returns `true` when this column supports sorting.
    pub const fn is_sortable(&self) -> bool {
        self.keyed_value.is_some() || self.sort_key.is_some() || self.sort_num.is_some()
    }

    /// Returns `true` when this column supports inline editing.
    pub const fn is_editable(&self) -> bool {
        self.edit_seed.is_some() || self.keyed_edit_seed.is_some()
    }

    /// Converts this UI column metadata into a pure-Rust [`ColumnDef`].
    pub fn to_column_def(&self) -> ColumnDef<T> {
        let mut def = ColumnDef::new(self.key.clone());
        if let Some(kv) = self.keyed_value {
            def = def.keyed(kv);
        }
        if let Some(sk) = self.sort_key {
            def = def.sortable(sk);
        }
        if let Some(sn) = self.sort_num {
            def = def.sortable_num(sn);
        }
        def
    }
}
