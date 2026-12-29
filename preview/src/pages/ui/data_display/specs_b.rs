//! Static API specs for Data Display (part 2: primitives 6–10).

use dx_docs_kit::prelude::*;

use crate::charts_data::DataAttrRow;
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const KBD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Kbd",
    description: "Semantic <kbd> keycap primitives and grouping wrapper for documenting keyboard shortcuts.",
    badge: Some("Keys"),
    styled_code: r#"use adoreka_kit::ui::kbd;

rsx! {
    kbd::Group {
        class: "ak-kbd-group",
        kbd::Root { class: "ak-kbd", "Ctrl" }
        span { "+" }
        kbd::Root { class: "ak-kbd", "K" }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::kbd;

rsx! {
    kbd::Group {
        kbd::Root { "Ctrl" }
        "+"
        kbd::Root { "K" }
    }
}"#,
    anatomy: "kbd::Group { kbd::Root {} \"+\" kbd::Root {} }",
    parts: &[
        PartRow { name: "kbd::Root", role: "kbd", desc: "Single keycap element." },
        PartRow { name: "kbd::Group", role: "span", desc: "Chord grouping container." },
    ],
    props: &[],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "kbd | kbd-group",
        target: "element",
        desc: "Keycap styling hooks.",
    }],
    keys: &[],
    a11y_notes: "Uses native HTML <kbd> semantics for assistive technologies.",
};

pub const LIST_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "List",
    description: "Filterable sectioned list container with reactive search input, section headers/footers, and empty state fallback.",
    badge: Some("Filter"),
    styled_code: r#"use adoreka_kit::ui::list;

rsx! {
    list::Root {
        class: "ak-list",
        list::Search {
            class: "ak-input",
            placeholder: "Filter crates…".to_string(),
            aria_label: "Filter crates".to_string(),
        }
        list::Content {
            class: "ak-list-content",
            list::Section {
                list::SectionHeader { class: "ak-list-header", "Core" }
                list::Item { class: "ak-list-item", "adoreka-headless" }
                list::Item { class: "ak-list-item", "adoreka-charts" }
            }
        }
        list::Empty { class: "ak-list-empty", "No matching crates." }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::list;

rsx! {
    list::Root {
        list::Search { placeholder: "Filter…".to_string(), aria_label: "Filter items".to_string() }
        list::Content {
            list::Section {
                list::SectionHeader { "Core" }
                list::Item { "adoreka-headless" }
            }
        }
        list::Empty { "No matches." }
    }
}"#,
    anatomy: "list::Root { Search {} Content { Section { SectionHeader {} Item {} SectionFooter {} } } Empty {} }",
    parts: &[
        PartRow { name: "list::Search", role: "searchbox", desc: "Updates shared query signal." },
        PartRow { name: "list::Section", role: "group", desc: "Titled group of items." },
        PartRow { name: "list::Empty", role: "status", desc: "Shown when zero items match." },
    ],
    props: &[
        PropRow {
            name: "query / default_query",
            ty: "String",
            default: "\"\"",
            desc: "Controlled or initial filter query.",
        },
        PropRow {
            name: "filter_text",
            ty: "Option<String>",
            default: "None",
            desc: "Override match text on list::Item.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "list-*",
        target: "slots",
        desc: "Slot selectors.",
    }],
    keys: &[],
    a11y_notes: "Search input requires an accessible aria_label.",
};

pub const MARKDOWN_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Markdown",
    description: "Pure-Rust Markdown parser rendering headings, paragraphs, emphasis, inline code, and lists directly as safe RSX without raw HTML injection.",
    badge: Some("Safe RSX"),
    styled_code: r##"use adoreka_kit::ui::markdown;

rsx! {
    markdown::Root {
        class: "ak-markdown",
        source: "# Release Notes\n\nZero `eval` and **pure Rust** RSX rendering.".to_string(),
    }
}"##,
    headless_code: r##"use adoreka_kit::ui::markdown;

rsx! {
    markdown::Root {
        source: "# Title\n\nBody copy with `inline code`.".to_string(),
    }
}"##,
    anatomy: "markdown::Root { source: String }",
    parts: &[PartRow { name: "markdown::Root", role: "div", desc: "Safe RSX document container." }],
    props: &[PropRow {
        name: "source",
        ty: "String",
        default: "required",
        desc: "Markdown input string.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "markdown",
        target: "root",
        desc: "Prose styling hook.",
    }],
    keys: &[],
    a11y_notes: "Emits semantic heading, paragraph, list, and code elements directly.",
};
