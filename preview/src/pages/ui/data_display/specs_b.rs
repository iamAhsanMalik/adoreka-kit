//! Static API specs for Data Display (part 2: primitives 6–10).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const KBD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Kbd",
    description: "Semantic `<kbd>` keycap primitives and grouping wrapper for documenting keyboard shortcuts.",
    badge: Some("Keys"),
    styled_code: "use adoreka_kit::ui::kbd;\nrsx! { kbd::Group { kbd::Root { \"Ctrl\" } \"+\" kbd::Root { \"K\" } } }",
    headless_code: "// Renders native <kbd> elements with zero CSS.",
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
    styled_code: "use adoreka_kit::ui::list;\nrsx! { list::Root { list::Search { placeholder: \"Filter…\".into() } list::Content { /* Section & Item */ } list::Empty { \"None\" } } }",
    headless_code: "// Pure Rust case-insensitive substring filtering.",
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
    styled_code: "use adoreka_kit::ui::markdown;\nrsx! { markdown::Root { source: \"# Title\\nBody copy.\".into() } }",
    headless_code: "// Zero dangerous_inner_html, zero eval.",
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

pub const MARKER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Marker",
    description: "Inline status/annotation marker with 5 semantic variants (`Default`, `Info`, `Success`, `Warning`, `Destructive`), icon, label, and badge slots.",
    badge: Some("5 vars"),
    styled_code: "use adoreka_kit::ui::marker::{self, MarkerVariant};\nrsx! { marker::Root { variant: MarkerVariant::Success, marker::Icon { \"✓\" } marker::Label { \"Ready\" } } }",
    headless_code: "// Emits data-variant token with zero CSS.",
    anatomy: "marker::Root { variant, Icon {} Label {} Badge {} }",
    parts: &[
        PartRow { name: "marker::Root", role: "span", desc: "Inline marker wrapper." },
        PartRow { name: "Icon / Label / Badge", role: "span", desc: "Optional sub-slots." },
    ],
    props: &[PropRow {
        name: "variant",
        ty: "MarkerVariant",
        default: "Default",
        desc: "Semantic visual tone.",
    }],
    variants_info: &[PropRow {
        name: "MarkerVariant",
        ty: "enum",
        default: "Default",
        desc: "Default | Info | Success | Warning | Destructive",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-variant",
        values: "default | info | success | warning | destructive",
        target: "marker",
        desc: "Semantic tone selector.",
    }],
    keys: &[],
    a11y_notes: "Always pair icon markers with text labels so status is readable without color.",
};

pub const PRICING_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Pricing",
    description: "Monthly/Annual billing toggle and feature-rich pricing tier cards supporting badges, units, highlighted state, and CTA callbacks.",
    badge: Some("Billing"),
    styled_code: "use adoreka_kit::ui::pricing::{BillingPeriod, BillingToggle, PricingCard, PricingTier};\nlet tier = PricingTier::new(\"pro\", \"Pro\", \"$29\", \"$24\").highlighted(true);",
    headless_code: "// Pure semantic toggle and article cards.",
    anatomy: "BillingToggle { period, on_change }  |  PricingCard { tier, period, on_select }",
    parts: &[
        PartRow {
            name: "BillingToggle",
            role: "group",
            desc: "Switches Monthly vs Annual cadence.",
        },
        PartRow {
            name: "PricingCard",
            role: "article",
            desc: "Displays tier price, features, and CTA.",
        },
    ],
    props: &[
        PropRow {
            name: "period",
            ty: "BillingPeriod",
            default: "Monthly",
            desc: "Active billing cadence.",
        },
        PropRow {
            name: "highlighted",
            ty: "bool",
            default: "false",
            desc: "Marks recommended tier.",
        },
    ],
    variants_info: &[PropRow {
        name: "BillingPeriod",
        ty: "enum",
        default: "Monthly",
        desc: "Monthly | Annual",
    }],
    data_attrs: &[
        DataAttrRow {
            attr: "data-period",
            values: "monthly | annual",
            target: "billing-toggle",
            desc: "Selected cadence.",
        },
        DataAttrRow {
            attr: "data-highlighted",
            values: "true",
            target: "pricing-card",
            desc: "Featured tier marker.",
        },
    ],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "Control",
        behavior: "Toggle billing period or select tier CTA.",
    }],
    a11y_notes: "Uses aria-pressed on billing toggle buttons and semantic feature lists.",
};
