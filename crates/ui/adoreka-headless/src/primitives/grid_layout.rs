//! Dashboard grid layout primitives and pure-Rust rectangle clamping math.

use dioxus::prelude::*;

/// Position and span of an item placed inside a column-based dashboard grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridItemRect {
    /// Zero-based starting column.
    pub col: usize,
    /// Zero-based starting row.
    pub row: usize,
    /// Column span (`>= 1`).
    pub col_span: usize,
    /// Row span (`>= 1`).
    pub row_span: usize,
}

impl GridItemRect {
    /// Constructs a new [`GridItemRect`] enforcing minimum span `1`.
    #[must_use]
    pub const fn new(col: usize, row: usize, col_span: usize, row_span: usize) -> Self {
        Self {
            col,
            row,
            col_span: if col_span == 0 { 1 } else { col_span },
            row_span: if row_span == 0 { 1 } else { row_span },
        }
    }
}

/// Clamps `rect` so its span fits within `columns`.
#[must_use]
pub fn clamp_item_rect(rect: &GridItemRect, columns: usize) -> GridItemRect {
    let cols = columns.max(1);
    let col_span = rect.col_span.clamp(1, cols);
    let col = rect.col.min(cols - col_span);
    GridItemRect { col, row: rect.row, col_span, row_span: rect.row_span.max(1) }
}

/// Nudges `rect` by `(dx, dy)` grid cells and clamps to `columns`.
#[must_use]
pub fn nudge_item_rect(rect: &GridItemRect, dx: isize, dy: isize, columns: usize) -> GridItemRect {
    let col = rect.col.saturating_add_signed(dx);
    let row = rect.row.saturating_add_signed(dy);
    clamp_item_rect(&GridItemRect { col, row, ..*rect }, columns)
}

/// Resizes `rect` by `(dw, dh)` grid cells and clamps to `columns`.
#[must_use]
pub fn resize_item_rect(rect: &GridItemRect, dw: isize, dh: isize, columns: usize) -> GridItemRect {
    let col_span = rect.col_span.saturating_add_signed(dw).max(1);
    let row_span = rect.row_span.saturating_add_signed(dh).max(1);
    clamp_item_rect(&GridItemRect { col_span, row_span, ..*rect }, columns)
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Total number of grid columns.
    #[props(default = 12)]
    pub columns: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] widgets.
    pub children: Element,
}

/// CSS-grid dashboard layout container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let cols = props.columns.max(1);
    rsx! {
        div {
            "data-slot": "grid-layout",
            "data-columns": "{cols}",
            style: "display: grid; grid-template-columns: repeat({cols}, minmax(0, 1fr));",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Grid placement and span.
    pub rect: GridItemRect,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Widget content.
    pub children: Element,
}

/// Individual grid cell item positioned via CSS `grid-column` / `grid-row`.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let r = props.rect;
    let style = format!(
        "grid-column: {} / span {}; grid-row: {} / span {};",
        r.col + 1,
        r.col_span.max(1),
        r.row + 1,
        r.row_span.max(1)
    );
    rsx! {
        div {
            "data-slot": "grid-layout-item",
            style: "{style}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Handle`].
#[derive(Props, Clone, PartialEq)]
pub struct HandleProps {
    /// Accessible drag-handle label.
    #[props(default = "Move widget".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional handle icon/content.
    #[props(default)]
    pub children: Element,
}

/// Native button serving as a keyboard/pointer move handle.
#[component]
pub fn Handle(props: HandleProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-slot": "grid-layout-handle",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`ResizeHandle`].
#[derive(Props, Clone, PartialEq)]
pub struct ResizeHandleProps {
    /// Accessible resize-handle label.
    #[props(default = "Resize widget".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional resize icon/content.
    #[props(default)]
    pub children: Element,
}

/// Native button serving as a keyboard/pointer resize handle.
#[component]
pub fn ResizeHandle(props: ResizeHandleProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-slot": "grid-layout-resize",
            ..props.attributes,
            {props.children}
        }
    }
}
