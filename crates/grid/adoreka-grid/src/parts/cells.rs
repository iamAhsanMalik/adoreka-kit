//! Roving-tabindex grid cell and inline-editable cell compound parts.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::column::GridAlign;
use crate::context::use_data_grid_context;
use crate::dom::data_flag;

/// Props for [`Cell`].
#[derive(Props, Clone, PartialEq)]
pub struct CellProps {
    /// Zero-based page-relative row index for roving tabindex.
    pub row_index: usize,
    /// Zero-based column index for roving tabindex.
    pub col_index: usize,
    /// Horizontal text alignment token.
    #[props(default)]
    pub align: GridAlign,
    /// Whether this cell belongs to a pinned column.
    #[props(default = false)]
    pub pinned: bool,
    /// Additional HTML attributes applied to `<td>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Cell content.
    pub children: Element,
}

/// WAI-ARIA `td[role="gridcell"]` participating in roving-tabindex keyboard navigation.
#[component]
pub fn Cell(props: CellProps) -> Element {
    let mut ctx = use_data_grid_context();
    let is_focused = *ctx.focus_cell.read() == Some((props.row_index, props.col_index));
    let kbd_focused = is_focused && *ctx.kbd_nav.read();
    let tab_index = if is_focused
        || (ctx.focus_cell.read().is_none() && props.row_index == 0 && props.col_index == 0)
    {
        0
    } else {
        -1
    };

    rsx! {
        td {
            role: "gridcell",
            "data-slot": "data-grid-cell",
            "data-align": props.align.as_str(),
            "data-pinned": if props.pinned { Some("left") },
            "data-kbd-focus": if kbd_focused { "true" },
            tabindex: "{tab_index}",
            onpointerdown: move |_| ctx.kbd_nav.set(false),
            onfocusin: move |_| ctx.focus_cell.set(Some((props.row_index, props.col_index))),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`EditableCell`].
#[derive(Props, Clone, PartialEq)]
pub struct EditableCellProps {
    /// Stable row identifier emitted to `on_commit`.
    pub row_id: String,
    /// Column key emitted to `on_commit`.
    pub column_key: &'static str,
    /// Initial seed value loaded into the inline editor.
    pub value: String,
    /// Zero-based page-relative row index for roving tabindex.
    pub row_index: usize,
    /// Zero-based column index for roving tabindex.
    pub col_index: usize,
    /// Horizontal text alignment token.
    #[props(default)]
    pub align: GridAlign,
    /// Whether this cell belongs to a pinned column.
    #[props(default = false)]
    pub pinned: bool,
    /// Fired with `(row_id, column_key, new_value)` when editing commits.
    pub on_commit: EventHandler<(String, &'static str, String)>,
    /// Additional HTML attributes applied to `<td>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Read-only display content shown when not editing.
    pub children: Element,
}

/// Inline-editable `td[role="gridcell"]` (double-click/`Enter` to edit, `Enter`/blur to commit, `Escape` to cancel).
#[component]
pub fn EditableCell(props: EditableCellProps) -> Element {
    let mut ctx = use_data_grid_context();
    let mut editing = use_signal(|| false);
    let mut draft = use_signal(|| props.value.clone());

    let is_focused = *ctx.focus_cell.read() == Some((props.row_index, props.col_index));
    let kbd_focused = is_focused && *ctx.kbd_nav.read();
    let tab_index = if is_focused
        || (ctx.focus_cell.read().is_none() && props.row_index == 0 && props.col_index == 0)
    {
        0
    } else {
        -1
    };

    let seed_dbl = props.value.clone();
    let seed_key = props.value.clone();
    let rid_blur = props.row_id.clone();
    let rid_key = props.row_id.clone();
    let col_key = props.column_key;

    rsx! {
        td {
            role: "gridcell",
            "data-slot": "data-grid-editable-cell",
            "data-align": props.align.as_str(),
            "data-pinned": if props.pinned { Some("left") },
            "data-editing": data_flag(*editing.read()),
            "data-kbd-focus": if kbd_focused && !*editing.read() { "true" },
            tabindex: "{tab_index}",
            onpointerdown: move |_| ctx.kbd_nav.set(false),
            onfocusin: move |_| ctx.focus_cell.set(Some((props.row_index, props.col_index))),
            ondoubleclick: move |e: MouseEvent| {
                e.stop_propagation();
                draft.set(seed_dbl.clone());
                editing.set(true);
            },
            onkeydown: move |e: KeyboardEvent| {
                if !*editing.read() && e.key() == Key::Named(NamedKey::Enter) {
                    e.prevent_default();
                    e.stop_propagation();
                    draft.set(seed_key.clone());
                    editing.set(true);
                }
            },
            ..props.attributes,
            if *editing.read() {
                input {
                    r#type: "text",
                    "data-slot": "data-grid-cell-editor",
                    autofocus: true,
                    value: "{draft}",
                    oninput: move |e: FormEvent| draft.set(e.value()),
                    onkeydown: move |e: KeyboardEvent| {
                        e.stop_propagation();
                        match e.key() {
                            Key::Named(NamedKey::Enter) => {
                                e.prevent_default();
                                editing.set(false);
                                props.on_commit.call((rid_key.clone(), col_key, draft.read().clone()));
                            }
                            Key::Named(NamedKey::Escape) => {
                                e.prevent_default();
                                editing.set(false);
                            }
                            _ => {}
                        }
                    },
                    onblur: move |_| {
                        if *editing.read() {
                            editing.set(false);
                            props.on_commit.call((rid_blur.clone(), col_key, draft.read().clone()));
                        }
                    },
                }
            } else {
                {props.children}
            }
        }
    }
}
