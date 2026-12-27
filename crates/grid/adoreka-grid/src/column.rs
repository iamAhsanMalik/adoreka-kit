//! Column definitions, alignment, and vertical density presets for `adoreka-grid`.

use std::fmt;

use adoreka_grid_core::{Aggregate, ColumnDef, Key};
use dioxus::prelude::Element;

/// Text projection function for sorting, filtering, and CSV export.
pub type SortKeyFn<T> = fn(&T) -> String;

/// Numeric projection function for sorting, filtering, and aggregation.
pub type SortNumFn<T> = fn(&T) -> f64;

/// Cell renderer function producing Dioxus RSX for a single row cell.
pub type CellRenderFn<T> = fn(&T) -> Element;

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
    /// Optional text sort/filter/export projection.
    pub sort_key: Option<SortKeyFn<T>>,
    /// Optional numeric sort/filter/aggregate projection.
    pub sort_num: Option<SortNumFn<T>>,
    /// Optional explicit CSV cell projection (takes precedence over `sort_key` and `sort_num`).
    pub csv: Option<SortKeyFn<T>>,
    /// Optional footer aggregate calculation.
    pub aggregate: Option<Aggregate>,
    /// Optional initial value extractor enabling inline editing on this column.
    pub edit_seed: Option<SortKeyFn<T>>,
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
            sort_key: self.sort_key,
            sort_num: self.sort_num,
            csv: self.csv,
            aggregate: self.aggregate,
            edit_seed: self.edit_seed,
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
            .field("sort_key", &self.sort_key.map(|_| "<fn>"))
            .field("sort_num", &self.sort_num.map(|_| "<fn>"))
            .field("csv", &self.csv.map(|_| "<fn>"))
            .field("aggregate", &self.aggregate)
            .field("edit_seed", &self.edit_seed.map(|_| "<fn>"))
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
            && opt_fn_addr_eq(self.sort_key, other.sort_key)
            && opt_fn_addr_eq(self.sort_num, other.sort_num)
            && opt_fn_addr_eq(self.csv, other.csv)
            && opt_fn_addr_eq(self.edit_seed, other.edit_seed)
    }
}

impl<T: 'static> GridColumn<T> {
    /// Creates a new column definition with a key, header label, and cell renderer.
    pub fn new(key: impl Into<Key>, label: impl Into<Key>, render: CellRenderFn<T>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            render,
            sort_key: None,
            sort_num: None,
            csv: None,
            aggregate: None,
            edit_seed: None,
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

    /// Returns `true` when this column supports sorting.
    pub const fn is_sortable(&self) -> bool {
        self.sort_key.is_some() || self.sort_num.is_some()
    }

    /// Returns `true` when this column supports inline editing.
    pub const fn is_editable(&self) -> bool {
        self.edit_seed.is_some()
    }

    /// Converts this UI column metadata into a pure-Rust [`ColumnDef`].
    pub fn to_column_def(&self) -> ColumnDef<T> {
        let mut def = ColumnDef::new(self.key.clone());
        if let Some(sk) = self.sort_key {
            def = def.sortable(sk);
        }
        if let Some(sn) = self.sort_num {
            def = def.sortable_num(sn);
        }
        def
    }
}
