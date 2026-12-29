//! Static API specs for Data Display (part 2b: Marker & Pricing).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const MARKER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Marker",
    description: "Inline status/annotation marker with 5 semantic variants (Default, Info, Success, Warning, Destructive), icon, label, and badge slots.",
    badge: Some("5 vars"),
    styled_code: r#"use adoreka_kit::ui::marker::{self, MarkerVariant};

rsx! {
    marker::Root {
        class: "ak-marker",
        variant: MarkerVariant::Success,
        marker::Label { "Ready" }
        marker::Badge { "v0.2" }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::marker::{self, MarkerVariant};

rsx! {
    marker::Root {
        variant: MarkerVariant::Success,
        marker::Label { "Ready" }
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::pricing::{BillingPeriod, BillingToggle, PricingCard, PricingTier};

let mut period = use_signal(|| BillingPeriod::Monthly);
let tier = PricingTier::new("pro", "Pro", "$29", "$24")
    .highlighted(true)
    .features(["Unlimited workspaces", "Priority support"]);

rsx! {
    div { class: "ak-pricing-stack",
        BillingToggle {
            class: "ak-billing-toggle",
            period: period(),
            on_change: move |next| period.set(next),
        }
        PricingCard { class: "ak-pricing-card", tier, period: period(), on_select: move |_| {} }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::pricing::{BillingPeriod, BillingToggle, PricingCard, PricingTier};

let mut period = use_signal(|| BillingPeriod::Monthly);
let tier = PricingTier::new("pro", "Pro", "$29", "$24").highlighted(true);

rsx! {
    BillingToggle { period: period(), on_change: move |next| period.set(next) }
    PricingCard { tier, period: period(), on_select: move |_| {} }
}"#,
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
