//! Static API specs for Data Display (part 3: remaining 5 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::DataAttrRow;
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const STAT_CARD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Stat Card",
    description: "Semantic KPI <article> card displaying metric label, value, delta, StatTrend (Neutral, Up, Down), subtitle, icon, and pure-Rust inline SVG sparkline.",
    badge: Some("KPI"),
    styled_code: r#"use adoreka_kit::ui::stat_card::{StatCard, StatTrend};

rsx! {
    StatCard {
        class: "ak-stat-card",
        label: "Active users".to_string(),
        value: "48,290".to_string(),
        delta: Some("+14.2%".to_string()),
        trend: StatTrend::Up,
        sparkline: Some(vec![24.0, 29.0, 31.0, 38.0, 42.0, 48.0]),
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::stat_card::{StatCard, StatTrend};

rsx! {
    StatCard {
        label: "Active users".to_string(),
        value: "48,290".to_string(),
        delta: Some("+14.2%".to_string()),
        trend: StatTrend::Up,
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::text_view;

rsx! {
    text_view::Root {
        class: "ak-text-view",
        text_view::Content {
            class: "ak-text-view-content",
            source: "Compile with headless defaults for minimal bundle size.".to_string(),
        }
        text_view::CodeBlock {
            class: "ak-code-block",
            language: Some("rust".to_string()),
            "let ready = true;"
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::text_view;

rsx! {
    text_view::Root {
        text_view::Content { source: "Summary copy.".to_string() }
        text_view::CodeBlock { language: Some("rust".to_string()), "let ready = true;" }
    }
}"#,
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
