//! Static API specs for Data Display (part 1b: Diff, `DragAndDropList`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const DIFF_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Diff Viewer",
    description: "Pure-Rust LCS line-by-line diff viewer supporting Unified and Split modes with screen-reader Added/Removed prefixes.",
    badge: Some("2 modes"),
    styled_code: r#"use adoreka_kit::ui::diff::{self, DiffMode, compute_line_diff};
use dioxus::prelude::*;

#[component]
pub fn CodeDiffViewer() -> Element {
    let lines = compute_line_diff("let v = 1;", "let v = 2;");
    rsx! {
        diff::Root { mode: DiffMode::Unified,
            for (idx, line) in lines.into_iter().enumerate() {
                diff::Line { key: "{idx}", kind: line.kind, "{line.text}" }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::diff::{self, DiffMode, compute_line_diff};
use dioxus::prelude::*;

#[component]
pub fn HeadlessDiff() -> Element {
    let lines = compute_line_diff("old", "new");
    rsx! { diff::Root { mode: DiffMode::Unified, "{lines.len()} diff lines" } }
}"#,
    anatomy: "diff::Root { Header { Title {} Stats {} ModeToggle {} } Body { lines } }",
    parts: &[
        PartRow { name: "diff::Root", role: "region", desc: "Mode coordinator (Unified / Split)." },
        PartRow {
            name: "diff::ModeToggle",
            role: "button",
            desc: "Switches unified vs split view.",
        },
        PartRow { name: "diff::Body", role: "div", desc: "Renders DiffLine rows." },
    ],
    props: &[
        PropRow {
            name: "original / modified",
            ty: "String",
            default: "required",
            desc: "Left and right source text.",
        },
        PropRow {
            name: "mode",
            ty: "ReadSignal<Option<DiffMode>>",
            default: "None",
            desc: "Controlled mode override.",
        },
    ],
    variants_info: &[PropRow {
        name: "DiffMode",
        ty: "enum",
        default: "Unified",
        desc: "Unified | Split",
    }],
    data_attrs: &[
        DataAttrRow {
            attr: "data-mode",
            values: "unified | split",
            target: "diff",
            desc: "Current layout mode.",
        },
        DataAttrRow {
            attr: "data-kind",
            values: "context | added | removed",
            target: "line",
            desc: "Row change classification.",
        },
    ],
    keys: &[],
    a11y_notes: "Exposes text prefixes (Added / Removed) so change meaning never relies on color alone.",
};

pub const DND_LIST_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Drag & Drop List",
    description: "Accessible keyboard-reorderable list with screen-reader instructions, polite live-region announcements, and drop indicators.",
    badge: Some("A11y"),
    styled_code: r#"use adoreka_kit::ui::drag_and_drop_list as dnd;
use dioxus::prelude::*;

#[component]
pub fn ReorderableTasks() -> Element {
    let items = vec!["Design tokens".to_owned(), "Headless API".to_owned()];
    rsx! {
        dnd::Root { default_items: items.clone(),
            dnd::Instructions {}
            dnd::LiveRegion {}
            dnd::Items {
                for (index, label) in items.iter().enumerate() {
                    dnd::Item { key: "{label}", index, "{label}" }
                }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::drag_and_drop_list as dnd;
use dioxus::prelude::*;

#[component]
pub fn HeadlessDndList() -> Element {
    let items = vec!["Item 1".to_owned(), "Item 2".to_owned()];
    rsx! { dnd::Root { default_items: items, dnd::Items {} } }
}"#,
    anatomy: "Root { Instructions {} LiveRegion {} Items { DropIndicator {} Item { index } } }",
    parts: &[
        PartRow { name: "Root", role: "div", desc: "Manages list order and grabbed index." },
        PartRow { name: "LiveRegion", role: "status", desc: "Announces item position moves." },
        PartRow { name: "Item", role: "listitem", desc: "Keyboard-movable row." },
    ],
    props: &[
        PropRow {
            name: "default_items",
            ty: "Vec<String>",
            default: "[]",
            desc: "Initial ordered items.",
        },
        PropRow {
            name: "on_reorder",
            ty: "Callback<Vec<String>>",
            default: "noop",
            desc: "Fires after move.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-grabbing",
        values: "true",
        target: "dnd-list",
        desc: "Present while an item is grabbed.",
    }],
    keys: &[
        KeyRow { key: "Space", scope: "Item", behavior: "Grab or drop the focused item." },
        KeyRow {
            key: "ArrowUp / ArrowDown",
            scope: "Item",
            behavior: "Move grabbed item one slot.",
        },
    ],
    a11y_notes: "Provides non-pointer reordering with explicit Instructions and aria-live announcements.",
};
