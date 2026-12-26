//! Static API specs for Data Display (part 1: first 5 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const AVATAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Avatar",
    description: "Accessible user avatar container tracking image loading state (`loading`, `loaded`, `error`) and gracefully revealing initials fallback.",
    badge: Some("Fallback"),
    styled_code: "use adoreka_kit::ui::avatar;\nrsx! { avatar::Root { avatar::Image { src: url, alt: \"User\".into() } avatar::Fallback { \"AK\" } } }",
    headless_code: "// Emits data-state=\"loading|loaded|error\" with zero CSS.",
    anatomy: "avatar::Root { avatar::Image { src, alt } avatar::Fallback {} }",
    parts: &[
        PartRow {
            name: "avatar::Root",
            role: "span",
            desc: "State coordinator for image/fallback.",
        },
        PartRow {
            name: "avatar::Image",
            role: "img",
            desc: "Avatar image with required alt text.",
        },
        PartRow { name: "avatar::Fallback", role: "span", desc: "Initials/icon fallback." },
    ],
    props: &[
        PropRow {
            name: "src",
            ty: "ReadSignal<String>",
            default: "required",
            desc: "Image source URL or data URI.",
        },
        PropRow {
            name: "alt",
            ty: "ReadSignal<String>",
            default: "required",
            desc: "WCAG 1.1.1 alt text.",
        },
    ],
    variants_info: &[PropRow {
        name: "AvatarState",
        ty: "enum",
        default: "Loading",
        desc: "Loading | Loaded | Error",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-state",
        values: "loading | loaded | error",
        target: "avatar",
        desc: "Current image load state.",
    }],
    keys: &[],
    a11y_notes: "Requires explicit alt text on avatar::Image (use \"\" only for decorative images).",
};

pub const CODE_BLOCK_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Code Block",
    description: "Monospace code snippet block supporting optional title header, language badge, line numbers, and copy-to-clipboard button.",
    badge: Some("Copy"),
    styled_code: "use adoreka_kit::ui::code_block::CodeBlock;\nrsx! { CodeBlock { code: \"fn main() {}\".into(), language: Some(\"rust\".into()), show_line_numbers: true, copyable: true } }",
    headless_code: "// Semantic <pre><code> container with optional header.",
    anatomy: "CodeBlock { code, language?, title?, show_line_numbers, copyable, on_copy? }",
    parts: &[PartRow {
        name: "CodeBlock",
        role: "region",
        desc: "Header bar, copy button, and <pre><code> body.",
    }],
    props: &[
        PropRow { name: "code", ty: "String", default: "required", desc: "Raw source text." },
        PropRow {
            name: "show_line_numbers",
            ty: "bool",
            default: "false",
            desc: "Prepends numeric gutter.",
        },
        PropRow {
            name: "copyable",
            ty: "bool",
            default: "false",
            desc: "Renders copy action button.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "code-block",
        target: "root",
        desc: "Styling hook for container.",
    }],
    keys: &[],
    a11y_notes: "Copy control uses a native <button> with descriptive aria-label.",
};

pub const DESCRIPTION_LIST_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Description List",
    description: "Semantic key-value metadata layout rendering native HTML `<dl>`, `<dt>`, and `<dd>` elements.",
    badge: Some("DL"),
    styled_code: "use adoreka_kit::ui::description_list;\nrsx! { description_list::Root { description_list::Item { description_list::Term { \"Key\" } description_list::Details { \"Value\" } } } }",
    headless_code: "// Pure semantic <dl>/<dt>/<dd> markup.",
    anatomy: "description_list::Root { Item { Term {} Details {} } }",
    parts: &[
        PartRow { name: "Root", role: "dl", desc: "Definition list container." },
        PartRow { name: "Item", role: "div", desc: "Term/details grouping wrapper." },
        PartRow { name: "Term / Details", role: "dt / dd", desc: "Label and value elements." },
    ],
    props: &[],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "description-list-*",
        target: "slots",
        desc: "Slot selectors.",
    }],
    keys: &[],
    a11y_notes: "Uses native HTML definition list semantics for screen readers.",
};

pub const DIFF_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Diff Viewer",
    description: "Pure-Rust LCS line-by-line diff viewer supporting Unified and Split modes with screen-reader Added/Removed prefixes.",
    badge: Some("2 modes"),
    styled_code: "use adoreka_kit::ui::diff::{self, DiffMode, compute_line_diff};\nlet lines = compute_line_diff(old, new);",
    headless_code: "// Works unstyled with zero CSS or JS.",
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
    styled_code: "use adoreka_kit::ui::drag_and_drop_list as dnd;\nrsx! { dnd::Root { default_items, dnd::Instructions {} dnd::LiveRegion {} dnd::Items { /* dnd::Item */ } } }",
    headless_code: "// Full keyboard reordering with zero external drag libraries.",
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
