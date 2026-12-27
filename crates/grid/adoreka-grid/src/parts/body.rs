//! Table body, spacer-windowed [`VirtualBody`], collapsible [`GroupHeader`], [`Row`], and [`Empty`].

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::context::use_data_grid_context;
use crate::dom::data_flag;
use crate::virtualize::virtual_window;

/// Props for [`Body`].
#[derive(Props, Clone, PartialEq)]
pub struct BodyProps {
    /// Additional HTML attributes applied to `<tbody>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Row`], [`GroupHeader`], or [`Empty`] elements.
    pub children: Element,
}

/// Standard `<tbody>` container for non-virtualized grids.
#[component]
pub fn Body(props: BodyProps) -> Element {
    rsx! {
        tbody {
            "data-slot": "data-grid-body",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`VirtualBody`].
#[derive(Props, Clone)]
pub struct VirtualBodyProps {
    /// Total rows in the current page to virtualize.
    pub row_count: usize,
    /// Fixed row height in pixels.
    #[props(default = 40.0)]
    pub row_height: f64,
    /// Scrollable viewport height in pixels.
    #[props(default = 420.0)]
    pub viewport_height: f64,
    /// Extra rows rendered above and below the viewport window.
    #[props(default = 5)]
    pub overscan: usize,
    /// Column span used for top and bottom spacer rows.
    #[props(default = 1)]
    pub col_span: usize,
    /// Renderer invoked only for visible row indices.
    pub render_row: Callback<usize, Element>,
    /// Additional HTML attributes applied to `<tbody>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

impl PartialEq for VirtualBodyProps {
    fn eq(&self, other: &Self) -> bool {
        self.row_count == other.row_count
            && (self.row_height - other.row_height).abs() < f64::EPSILON
            && (self.viewport_height - other.viewport_height).abs() < f64::EPSILON
            && self.overscan == other.overscan
            && self.col_span == other.col_span
            && self.render_row == other.render_row
            && self.attributes == other.attributes
    }
}

/// Spacer-windowed `<tbody>` mounting only rows inside the active viewport window.
#[component]
pub fn VirtualBody(props: VirtualBodyProps) -> Element {
    let ctx = use_data_grid_context();
    let mut row_count_sig = use_signal(|| props.row_count);
    let mut row_height_sig = use_signal(|| props.row_height);
    let mut viewport_height_sig = use_signal(|| props.viewport_height);
    let mut overscan_sig = use_signal(|| props.overscan);
    if *row_count_sig.peek() != props.row_count {
        row_count_sig.set(props.row_count);
    }
    if (*row_height_sig.peek() - props.row_height).abs() >= f64::EPSILON {
        row_height_sig.set(props.row_height);
    }
    if (*viewport_height_sig.peek() - props.viewport_height).abs() >= f64::EPSILON {
        viewport_height_sig.set(props.viewport_height);
    }
    if *overscan_sig.peek() != props.overscan {
        overscan_sig.set(props.overscan);
    }
    // Memoize over reactive signals so filtering/paging always recomputes window bounds
    // while sub-row pixel scroll deltas avoid re-rendering mounted rows.
    let window = use_memo(move || {
        virtual_window(
            *row_count_sig.read(),
            *row_height_sig.read(),
            *viewport_height_sig.read(),
            *ctx.scroll_top.read(),
            *overscan_sig.read(),
        )
    });
    let (start, end, top_px, bottom_px) = *window.read();
    let span = props.col_span.max(1);

    rsx! {
        tbody {
            "data-slot": "data-grid-virtual-body",
            "data-virtual-start": "{start}",
            "data-virtual-end": "{end}",
            ..props.attributes,
            if top_px > 0.0 {
                tr {
                    "aria-hidden": "true",
                    "data-slot": "data-grid-spacer-top",
                    style: "height:{top_px}px;",
                    td { colspan: "{span}", style: "padding:0;border:0;" }
                }
            }
            for idx in start..end {
                {props.render_row.call(idx)}
            }
            if bottom_px > 0.0 {
                tr {
                    "aria-hidden": "true",
                    "data-slot": "data-grid-spacer-bottom",
                    style: "height:{bottom_px}px;",
                    td { colspan: "{span}", style: "padding:0;border:0;" }
                }
            }
        }
    }
}

/// Props for [`GroupHeader`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupHeaderProps {
    /// Stable group key toggled in [`crate::DataGridContext::collapsed_groups`].
    pub group_key: String,
    /// Number of columns to span.
    #[props(default = 1)]
    pub col_span: usize,
    /// Additional HTML attributes applied to `<tr>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Group header title or summary content.
    pub children: Element,
}

/// Collapsible group header row with keyboard `Enter`/`Space` and `aria-expanded` state.
#[component]
pub fn GroupHeader(props: GroupHeaderProps) -> Element {
    let mut ctx = use_data_grid_context();
    let collapsed = ctx.is_group_collapsed(&props.group_key);
    let gkey_click = props.group_key.clone();
    let gkey_key = props.group_key.clone();

    rsx! {
        tr {
            role: "row",
            "data-slot": "data-grid-group-header",
            "data-collapsed": data_flag(collapsed),
            ..props.attributes,
            td {
                colspan: "{props.col_span.max(1)}",
                button {
                    r#type: "button",
                    "aria-expanded": if collapsed { "false" } else { "true" },
                    style: "all: unset; display: flex; align-items: center; gap: 0.375rem; width: 100%; min-height: 2rem; cursor: pointer; font: inherit;",
                    onclick: move |_| ctx.toggle_group(&gkey_click),
                    onkeydown: move |e: KeyboardEvent| {
                        let activate = matches!(e.key(), Key::Named(NamedKey::Enter))
                            || matches!(e.key(), Key::Character(ref ch) if ch == " ");
                        if activate {
                            e.prevent_default();
                            e.stop_propagation();
                            ctx.toggle_group(&gkey_key);
                        }
                    },
                    {props.children}
                }
            }
        }
    }
}

/// Props for [`Row`].
#[derive(Props, Clone, PartialEq)]
pub struct RowProps {
    /// Stable row identifier used for selection tracking.
    pub row_id: String,
    /// Zero-based index on the active page (used to compute `aria-rowindex`).
    pub index: usize,
    /// Additional HTML attributes applied to `<tr>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`crate::Cell`] or [`crate::EditableCell`] elements.
    pub children: Element,
}

/// WAI-ARIA `tr[role="row"]` emitting `aria-rowindex`, `aria-selected`, and `data-selected`.
#[component]
pub fn Row(props: RowProps) -> Element {
    let ctx = use_data_grid_context();
    let is_selected = ctx.is_selected(&props.row_id);
    let aria_rowindex = ctx
        .page_index
        .read()
        .saturating_mul(*ctx.page_size.read())
        .saturating_add(props.index)
        .saturating_add(2);

    rsx! {
        tr {
            role: "row",
            "data-slot": "data-grid-row",
            "aria-rowindex": "{aria_rowindex}",
            "aria-selected": if is_selected { "true" } else { "false" },
            "data-selected": data_flag(is_selected),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Empty`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyProps {
    /// Number of columns to span across the table.
    #[props(default = 1)]
    pub col_span: usize,
    /// Additional HTML attributes applied to `<tr>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Empty-state message or markup.
    pub children: Element,
}

/// Spanning empty-state row displayed when zero rows match the active query.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    rsx! {
        tr {
            role: "row",
            "data-slot": "data-grid-empty",
            ..props.attributes,
            td {
                colspan: "{props.col_span.max(1)}",
                {props.children}
            }
        }
    }
}

/// Props for [`DetailRow`].
#[derive(Props, Clone, PartialEq)]
pub struct DetailRowProps {
    /// Stable row identifier checked against [`crate::DataGridContext::expanded_rows`].
    pub row_id: String,
    /// Number of columns to span across the table.
    #[props(default = 1)]
    pub col_span: usize,
    /// Additional HTML attributes applied to `<tr>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Expanded master-detail panel content.
    pub children: Element,
}

/// Expandable master-detail row rendered only when `row_id` is expanded in [`crate::DataGridContext`].
#[component]
pub fn DetailRow(props: DetailRowProps) -> Element {
    let ctx = use_data_grid_context();
    if !ctx.is_row_expanded(&props.row_id) {
        return rsx! {};
    }
    rsx! {
        tr {
            role: "row",
            "data-slot": "data-grid-detail-row",
            ..props.attributes,
            td {
                role: "gridcell",
                colspan: "{props.col_span.max(1)}",
                {props.children}
            }
        }
    }
}
