//! Dashboard grid layout primitives with keyboard-driven move/resize handles and clamping math.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::merge_attributes;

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
    let col = rect.col.min(cols.saturating_sub(col_span));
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

#[derive(Clone, Copy)]
struct GridCtx {
    columns: Signal<usize>,
}

#[derive(Clone, Copy)]
struct GridItemCtx {
    rect: Memo<GridItemRect>,
    set_rect: Callback<GridItemRect>,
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
    let mut columns = use_signal(|| cols);
    use_effect(use_reactive!(|(cols,)| {
        if *columns.peek() != cols {
            columns.set(cols);
        }
    }));
    use_context_provider(|| GridCtx { columns });
    let base_style =
        format!("display: grid; grid-template-columns: repeat({cols}, minmax(0, 1fr));");
    let merged = merge_attributes(vec![
        vec![Attribute::new("style", base_style, None, false)],
        props.attributes,
    ]);
    rsx! {
        div {
            "data-slot": "grid-layout",
            "data-columns": "{cols}",
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Grid placement and span.
    pub rect: GridItemRect,
    /// Optional controlled grid placement overriding `rect`.
    pub controlled_rect: ReadSignal<Option<GridItemRect>>,
    /// Optional callback fired when [`Handle`] or [`ResizeHandle`] updates the item rectangle.
    #[props(default)]
    pub on_rect_change: Callback<GridItemRect>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Widget content.
    pub children: Element,
}

/// Individual grid cell item positioned via CSS `grid-column` / `grid-row`.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let rect_prop = props.rect;
    let on_change_prop = props.on_rect_change;
    let mut internal_rect = use_signal(|| rect_prop);
    let mut on_rect_change = use_signal(|| on_change_prop);
    use_effect(use_reactive!(|(rect_prop,)| {
        if *internal_rect.peek() != rect_prop {
            internal_rect.set(rect_prop);
        }
    }));
    use_effect(use_reactive!(|(on_change_prop,)| {
        on_rect_change.set(on_change_prop);
    }));
    let rect =
        use_memo(move || props.controlled_rect.cloned().unwrap_or_else(|| *internal_rect.read()));
    let set_rect = use_callback(move |next: GridItemRect| {
        if props.controlled_rect.peek().is_none() {
            internal_rect.set(next);
        }
        on_rect_change.peek().call(next);
    });
    use_context_provider(|| GridItemCtx { rect, set_rect });
    let cols = try_use_context::<GridCtx>().map_or(12, |g| *g.columns.read());
    let r = clamp_item_rect(&rect.read(), cols);
    let base_style = format!(
        "grid-column: {} / span {}; grid-row: {} / span {};",
        r.col.saturating_add(1),
        r.col_span.max(1),
        r.row.saturating_add(1),
        r.row_span.max(1)
    );
    let merged = merge_attributes(vec![
        vec![Attribute::new("style", base_style, None, false)],
        props.attributes,
    ]);
    rsx! {
        div {
            "data-slot": "grid-layout-item",
            "data-col": "{r.col}",
            "data-row": "{r.row}",
            "data-col-span": "{r.col_span}",
            "data-row-span": "{r.row_span}",
            ..merged,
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

/// Native button serving as a keyboard/pointer move handle (`Arrow` keys nudge position).
#[component]
pub fn Handle(props: HandleProps) -> Element {
    let grid = try_use_context::<GridCtx>();
    let item = try_use_context::<GridItemCtx>();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            aria_roledescription: "move handle",
            "data-slot": "grid-layout-handle",
            onkeydown: move |evt: KeyboardEvent| {
                let (dx, dy) = match evt.key() {
                    Key::Named(NamedKey::ArrowLeft) => (-1, 0),
                    Key::Named(NamedKey::ArrowRight) => (1, 0),
                    Key::Named(NamedKey::ArrowUp) => (0, -1),
                    Key::Named(NamedKey::ArrowDown) => (0, 1),
                    _ => return,
                };
                evt.prevent_default();
                if let Some(it) = item {
                    let cols = grid.map_or(12, |g| *g.columns.read());
                    let next = nudge_item_rect(&it.rect.read(), dx, dy, cols);
                    it.set_rect.call(next);
                }
            },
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

/// Native button serving as a keyboard/pointer resize handle (`Arrow` keys adjust span).
#[component]
pub fn ResizeHandle(props: ResizeHandleProps) -> Element {
    let grid = try_use_context::<GridCtx>();
    let item = try_use_context::<GridItemCtx>();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            aria_roledescription: "resize handle",
            "data-slot": "grid-layout-resize",
            onkeydown: move |evt: KeyboardEvent| {
                let (dw, dh) = match evt.key() {
                    Key::Named(NamedKey::ArrowLeft) => (-1, 0),
                    Key::Named(NamedKey::ArrowRight) => (1, 0),
                    Key::Named(NamedKey::ArrowUp) => (0, -1),
                    Key::Named(NamedKey::ArrowDown) => (0, 1),
                    _ => return,
                };
                evt.prevent_default();
                if let Some(it) = item {
                    let cols = grid.map_or(12, |g| *g.columns.read());
                    let next = resize_item_rect(&it.rect.read(), dw, dh, cols);
                    it.set_rect.call(next);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
