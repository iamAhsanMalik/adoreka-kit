//! Static API specs for Data Display (part 3b: Timeline, `TreeView`, `VirtualList`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const TIMELINE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Timeline",
    description: "Ordered activity timeline (<ol role=\"list\">) supporting 5 semantic tones (Neutral, Info, Success, Warning, Danger), actor labels, descriptions, and timestamps.",
    badge: Some("5 tones"),
    styled_code: r#"use adoreka_kit::ui::timeline::{Timeline, TimelineItem, TimelineTone};

let items = vec![
    TimelineItem::new("1", "Build verified", "2m ago").tone(TimelineTone::Success),
    TimelineItem::new("2", "Canary rollout", "Just now").tone(TimelineTone::Info),
];

rsx! {
    Timeline {
        class: "ak-timeline",
        aria_label: "Deployment activity".to_string(),
        items,
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::timeline::{Timeline, TimelineItem, TimelineTone};

let items = vec![
    TimelineItem::new("1", "Deployed", "2m ago").tone(TimelineTone::Success),
];

rsx! {
    Timeline { aria_label: "Activity".to_string(), items }
}"#,
    anatomy: "Timeline { items: Vec<TimelineItem>, aria_label }",
    parts: &[PartRow { name: "Timeline", role: "list", desc: "Ordered event feed container." }],
    props: &[
        PropRow {
            name: "items",
            ty: "Vec<TimelineItem>",
            default: "required",
            desc: "Ordered events to display.",
        },
        PropRow {
            name: "aria_label",
            ty: "String",
            default: "\"Activity timeline\"",
            desc: "Accessible list name.",
        },
    ],
    variants_info: &[PropRow {
        name: "TimelineTone",
        ty: "enum",
        default: "Neutral",
        desc: "Neutral | Info | Success | Warning | Danger",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-tone",
        values: "neutral | info | success | warning | danger",
        target: "timeline-item",
        desc: "Marker intent tone.",
    }],
    keys: &[],
    a11y_notes: "Uses <ol role=\"list\"> with descriptive aria-label.",
};

pub const TREE_VIEW_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Tree View",
    description: "Hierarchical WAI-ARIA tree widget (role=\"tree\", role=\"treeitem\") supporting nested levels, expand/collapse state, indicators, and selection callbacks.",
    badge: Some("ARIA"),
    styled_code: r#"use adoreka_kit::ui::tree_view;

rsx! {
    tree_view::Root {
        class: "ak-tree",
        aria_label: "Workspace files".to_string(),
        tree_view::Item {
            id: "src".to_string(),
            level: 1,
            tree_view::Trigger {
                class: "ak-tree-trigger",
                tree_view::Indicator { class: "ak-tree-chevron" }
                "src"
            }
            tree_view::Content {
                tree_view::Item {
                    id: "main".to_string(),
                    level: 2,
                    tree_view::Trigger { class: "ak-tree-trigger", "main.rs" }
                }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::tree_view;

rsx! {
    tree_view::Root {
        aria_label: "Files".to_string(),
        tree_view::Item {
            id: "src".to_string(),
            level: 1,
            tree_view::Trigger { "src" }
        }
    }
}"#,
    anatomy: "Root { Item { id, level, Trigger { Indicator {} } Content { Item {} } } }",
    parts: &[
        PartRow { name: "Root", role: "tree", desc: "Expanded/selected state provider." },
        PartRow { name: "Item", role: "treeitem", desc: "Hierarchical node exposing aria-level." },
        PartRow { name: "Trigger", role: "button", desc: "Toggles branch expansion & selection." },
    ],
    props: &[
        PropRow {
            name: "default_expanded",
            ty: "HashSet<String>",
            default: "{}",
            desc: "Initially open node IDs.",
        },
        PropRow {
            name: "on_select",
            ty: "Callback<String>",
            default: "noop",
            desc: "Fired on node activation.",
        },
    ],
    variants_info: &[],
    data_attrs: &[
        DataAttrRow {
            attr: "data-state",
            values: "open | closed",
            target: "tree-view-item",
            desc: "Expansion state.",
        },
        DataAttrRow {
            attr: "data-selected",
            values: "true",
            target: "tree-view-item",
            desc: "Selection marker.",
        },
    ],
    keys: &[
        KeyRow {
            key: "Enter / Space",
            scope: "Trigger",
            behavior: "Toggle expand or select node.",
        },
        KeyRow {
            key: "ArrowRight / ArrowLeft",
            scope: "Trigger",
            behavior: "Expand or collapse focused branch.",
        },
    ],
    a11y_notes: "Maintains explicit aria-level, aria-expanded, and aria-selected on every treeitem.",
};

pub const VIRTUAL_LIST_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Virtual List",
    description: "Fixed-row-height virtualized list window computing (start, end, top_spacer_px, bottom_spacer_px) for large datasets without DOM bloat.",
    badge: Some("Window"),
    styled_code: r#"use adoreka_kit::ui::virtual_list;

rsx! {
    virtual_list::Root {
        class: "ak-vlist",
        total_items: 5000,
        item_height: 36.0,
        viewport_height: 240.0,
        render_item: move |idx| rsx! {
            div { class: "ak-vlist-row", span { "Row #{idx + 1}" } span { "Active" } }
        },
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::virtual_list;

rsx! {
    virtual_list::Root {
        total_items: 5000,
        item_height: 36.0,
        viewport_height: 240.0,
        render_item: move |idx| rsx! { div { "Row #{idx + 1}" } },
    }
}"#,
    anatomy: "virtual_list::Root { total_items, item_height, viewport_height, overscan, render_item }",
    parts: &[PartRow {
        name: "virtual_list::Root",
        role: "list",
        desc: "Focusable scrollable viewport window.",
    }],
    props: &[
        PropRow {
            name: "total_items",
            ty: "usize",
            default: "required",
            desc: "Total logical item count.",
        },
        PropRow {
            name: "item_height / viewport_height",
            ty: "f64",
            default: "40.0 / 320.0",
            desc: "Row and viewport heights in px.",
        },
        PropRow {
            name: "overscan",
            ty: "usize",
            default: "3",
            desc: "Extra buffer rows above/below viewport.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "virtual-list | virtual-list-item",
        target: "list/row",
        desc: "Viewport and row selectors.",
    }],
    keys: &[KeyRow {
        key: "ArrowUp / ArrowDown / PageDown",
        scope: "Viewport",
        behavior: "Scrolls focusable list viewport.",
    }],
    a11y_notes: "Container sets tabindex=\"0\" for keyboard scrolling and hides spacer divs via aria-hidden.",
};
