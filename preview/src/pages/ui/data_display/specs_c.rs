//! Static API specs for Data Display (part 3: remaining 5 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const STAT_CARD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Stat Card",
    description: "Semantic KPI `<article>` card displaying metric label, value, delta, `StatTrend` (`Neutral`, `Up`, `Down`), subtitle, icon, and pure-Rust inline SVG sparkline.",
    badge: Some("KPI"),
    styled_code: "use adoreka_kit::ui::stat_card::{StatCard, StatTrend};\nrsx! { StatCard { label: \"Users\".into(), value: \"48,290\".into(), delta: Some(\"+14%\".into()), trend: StatTrend::Up } }",
    headless_code: "// Emits semantic <article> with decorative sparkline SVG.",
    anatomy: "StatCard { label, value, delta?, trend, subtitle?, icon?, sparkline? }",
    parts: &[PartRow {
        name: "StatCard",
        role: "article",
        desc: "KPI header, value, delta, and optional sparkline.",
    }],
    props: &[
        PropRow {
            name: "label / value",
            ty: "String",
            default: "required",
            desc: "Primary metric heading and figure.",
        },
        PropRow {
            name: "sparkline",
            ty: "Option<Vec<f64>>",
            default: "None",
            desc: "Decorative trend polyline.",
        },
    ],
    variants_info: &[PropRow {
        name: "StatTrend",
        ty: "enum",
        default: "Neutral",
        desc: "Neutral | Up | Down",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-trend",
        values: "neutral | up | down",
        target: "stat-card",
        desc: "Semantic trend direction.",
    }],
    keys: &[],
    a11y_notes: "Decorative icons and sparkline SVGs set aria-hidden=\"true\"; delta text conveys direction.",
};

pub const TEXT_VIEW_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Text View",
    description: "Compound rich-text display container combining prose content with embedded language-tagged code blocks.",
    badge: Some("Prose"),
    styled_code: "use adoreka_kit::ui::text_view;\nrsx! { text_view::Root { text_view::Content { source: \"Summary\".into() } text_view::CodeBlock { language: Some(\"rust\".into()), \"let ok = true;\" } } }",
    headless_code: "// Pure semantic wrapper with zero CSS.",
    anatomy: "text_view::Root { Content { source } CodeBlock { language? } }",
    parts: &[
        PartRow { name: "text_view::Root", role: "div", desc: "Outer text view container." },
        PartRow {
            name: "Content / CodeBlock",
            role: "div / pre",
            desc: "Prose and code sub-blocks.",
        },
    ],
    props: &[
        PropRow { name: "source", ty: "String", default: "required", desc: "Content text body." },
        PropRow {
            name: "language",
            ty: "Option<String>",
            default: "None",
            desc: "Code language token.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "text-view-*",
        target: "slots",
        desc: "Styling hooks.",
    }],
    keys: &[],
    a11y_notes: "Keeps readable line length and semantic code block markup.",
};

pub const TIMELINE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Timeline",
    description: "Ordered activity timeline (`<ol role=\"list\">`) supporting 5 semantic tones (`Neutral`, `Info`, `Success`, `Warning`, `Danger`), actor labels, descriptions, and timestamps.",
    badge: Some("5 tones"),
    styled_code: "use adoreka_kit::ui::timeline::{Timeline, TimelineItem, TimelineTone};\nlet items = vec![TimelineItem::new(\"1\", \"Deployed\", \"2m ago\").tone(TimelineTone::Success)];",
    headless_code: "// Renders ordered list markup with data-tone tokens.",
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
    description: "Hierarchical WAI-ARIA tree widget (`role=\"tree\"`, `role=\"treeitem\"`) supporting nested levels, expand/collapse state, indicators, and selection callbacks.",
    badge: Some("ARIA"),
    styled_code: "use adoreka_kit::ui::tree_view;\nrsx! { tree_view::Root { aria_label: \"Files\".into(), tree_view::Item { id: \"src\".into(), level: 1, tree_view::Trigger { \"src\" } } } }",
    headless_code: "// Full aria-level / aria-expanded / aria-selected tree semantics.",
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
    description: "Fixed-row-height virtualized list window computing `(start, end, top_spacer_px, bottom_spacer_px)` for large datasets without DOM bloat.",
    badge: Some("Window"),
    styled_code: "use adoreka_kit::ui::virtual_list;\nrsx! { virtual_list::Root { total_items: 5000, item_height: 36.0, viewport_height: 240.0, render_item } }",
    headless_code: "// Renders only visible rows plus overscan spacers.",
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
