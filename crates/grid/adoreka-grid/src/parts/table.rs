//! Scroll viewport, WAI-ARIA `grid` table, header section, and sortable column header cells.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::column::GridAlign;
use crate::context::use_data_grid_context;
use crate::dom::data_flag;

/// Props for [`Viewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ViewportProps {
    /// Optional fixed max-height in pixels when row virtualization is enabled.
    #[props(default)]
    pub max_height_px: Option<f64>,
    /// Additional HTML attributes applied to the scroll container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Table`] element.
    pub children: Element,
}

/// Scrollable viewport feeding `scroll_top` into [`crate::VirtualBody`].
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    let mut ctx = use_data_grid_context();
    let style = props
        .max_height_px
        .map(|h| format!("max-height:{h}px;overflow-y:auto;overflow-anchor:none;"))
        .unwrap_or_default();

    rsx! {
        div {
            "data-slot": "data-grid-viewport",
            style: "{style}",
            onscroll: move |e: ScrollEvent| ctx.scroll_top.set(e.data().scroll_top()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Table`].
#[derive(Props, Clone, PartialEq)]
pub struct TableProps {
    /// Extra non-data columns included in `aria-colcount`.
    #[props(default = 0)]
    pub extra_columns: usize,
    /// Additional HTML attributes applied to `<table>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Table sections ([`Header`], [`crate::Body`], [`crate::Footer`]).
    pub children: Element,
}

/// WAI-ARIA `table[role="grid"]` handling roving Arrows, Home, End, and Space selection.
#[component]
pub fn Table(props: TableProps) -> Element {
    let mut ctx = use_data_grid_context();
    let total = *ctx.total.read();
    let selectable = (ctx.selectable)();
    let col_count = *ctx.data_col_count.read() + usize::from(selectable) + props.extra_columns;
    let dom_id = ctx.grid_dom_id.read().clone();

    rsx! {
        table {
            id: "{dom_id}",
            role: "grid",
            "data-slot": "data-grid-table",
            "aria-rowcount": "{total.saturating_add(1)}",
            "aria-colcount": "{col_count}",
            "aria-multiselectable": if selectable { "true" },
            onkeydown: move |e: KeyboardEvent| {
                handle_grid_keydown(&mut ctx, &e, selectable);
            },
            ..props.attributes,
            {props.children}
        }
    }
}

fn handle_grid_keydown(
    ctx: &mut crate::context::DataGridContext,
    event: &KeyboardEvent,
    selectable: bool,
) {
    let Some((row, col)) = *ctx.focus_cell.peek() else { return };
    let max_row = ctx.visible_row_ids.read().len();
    let max_col = *ctx.data_col_count.read();
    if max_row == 0 || max_col == 0 {
        return;
    }
    let next = match event.key() {
        Key::Named(NamedKey::ArrowDown) => Some(((row + 1).min(max_row - 1), col)),
        Key::Named(NamedKey::ArrowUp) => Some((row.saturating_sub(1), col)),
        Key::Named(NamedKey::ArrowRight) => Some((row, (col + 1).min(max_col - 1))),
        Key::Named(NamedKey::ArrowLeft) => Some((row, col.saturating_sub(1))),
        Key::Named(NamedKey::Home) => Some((row, 0)),
        Key::Named(NamedKey::End) => Some((row, max_col - 1)),
        Key::Character(ref ch) if ch == " " && selectable => {
            event.prevent_default();
            let id = ctx.visible_row_ids.read().get(row).cloned();
            if let Some(id) = id {
                ctx.toggle_row(&id);
            }
            None
        }
        _ => None,
    };
    if let Some(coords) = next {
        event.prevent_default();
        ctx.kbd_nav.set(true);
        ctx.focus_cell.set(Some(coords));
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes applied to `<thead>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header rows containing [`HeaderCell`] elements.
    pub children: Element,
}

/// Table header section (`<thead>`).
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! {
        thead {
            "data-slot": "data-grid-header",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`HeaderCell`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderCellProps {
    /// Optional column key enabling sorting, pinning, and custom width lookup.
    #[props(default)]
    pub column_key: Option<&'static str>,
    /// Whether activating this header cycles sort order.
    #[props(default = false)]
    pub sortable: bool,
    /// Horizontal text alignment token.
    #[props(default)]
    pub align: GridAlign,
    /// Additional HTML attributes applied to `<th>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header cell label content.
    pub children: Element,
}

/// WAI-ARIA `th[role="columnheader"]` supporting click, Enter/Space, and Shift multi-sort.
#[component]
pub fn HeaderCell(props: HeaderCellProps) -> Element {
    let mut ctx = use_data_grid_context();
    let sort_dir = props.column_key.and_then(|k| ctx.sort_dir_for(k));
    let is_pinned = props.column_key.is_some_and(|k| ctx.is_column_pinned(k));
    let width_style = props
        .column_key
        .and_then(|k| ctx.column_width(k))
        .map(|w| format!("width:{w}px;min-width:{w}px;"))
        .unwrap_or_default();
    let aria_sort = match sort_dir {
        Some(true) => Some("ascending"),
        Some(false) => Some("descending"),
        None if props.sortable => Some("none"),
        None => None,
    };

    rsx! {
        th {
            role: "columnheader",
            scope: "col",
            style: "{width_style}",
            tabindex: if props.sortable { "0" },
            "data-slot": "data-grid-header-cell",
            "data-align": props.align.as_str(),
            "data-sortable": data_flag(props.sortable),
            "data-pinned": if is_pinned { Some("left") },
            "data-sort": match sort_dir {
                Some(true) => Some("asc"),
                Some(false) => Some("desc"),
                None => None,
            },
            "aria-sort": aria_sort,
            onclick: move |e: MouseEvent| {
                if props.sortable && let Some(key) = props.column_key {
                    if e.modifiers().shift() {
                        ctx.toggle_multi_sort(key);
                    } else {
                        ctx.toggle_sort(key);
                    }
                }
            },
            onkeydown: move |e: KeyboardEvent| {
                if props.sortable && let Some(key) = props.column_key {
                    let activate = matches!(e.key(), Key::Named(NamedKey::Enter))
                        || matches!(e.key(), Key::Character(ref ch) if ch == " ");
                    if activate {
                        e.prevent_default();
                        if e.modifiers().shift() {
                            ctx.toggle_multi_sort(key);
                        } else {
                            ctx.toggle_sort(key);
                        }
                    }
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
