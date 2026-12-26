//! Getting Started, Feature Flags, and Engineering Standards documentation pages.

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const FEATURE_ROWS: &[PropRow] = &[
    PropRow {
        name: "charts",
        ty: "default",
        default: "ON",
        desc: "Headless chart bundle (charts-cartesian, charts-polar, charts-candlestick, charts-canvas).",
    },
    PropRow {
        name: "charts-cartesian",
        ty: "feature",
        default: "via charts",
        desc: "Fine-grained headless Area, Line, Bar, Stacked, Waterfall, and Sparkline charts.",
    },
    PropRow {
        name: "charts-polar",
        ty: "feature",
        default: "via charts",
        desc: "Fine-grained headless Pie, Donut, and Radar polar charts.",
    },
    PropRow {
        name: "charts-candlestick",
        ty: "feature",
        default: "via charts",
        desc: "Fine-grained headless Candlestick / OHLC Bar charts and financial indicators.",
    },
    PropRow {
        name: "charts-canvas",
        ty: "feature",
        default: "via charts",
        desc: "Adaptive HTML Canvas2D renderer for high-density datasets.",
    },
    PropRow {
        name: "charts-world-map",
        ty: "feature",
        default: "OFF",
        desc: "177-country 3D Orthographic Globe and 2D Flat WorldMap engine.",
    },
    PropRow {
        name: "charts-serde",
        ty: "feature",
        default: "OFF",
        desc: "Serde Serialize / Deserialize derives for chart data models.",
    },
    PropRow {
        name: "charts-full",
        ty: "feature",
        default: "OFF",
        desc: "Enables charts plus charts-world-map and charts-serde.",
    },
    PropRow {
        name: "ui",
        ty: "feature",
        default: "OFF",
        desc: "Headless Dioxus 0.8 UI primitives (wired to adoreka-headless; opt-in styling via ui-styled).",
    },
    PropRow {
        name: "data-grid",
        ty: "feature",
        default: "OFF",
        desc: "Virtualized high-throughput Data Grid (wired to adoreka-grid; opt-in styling via data-grid-styled).",
    },
    PropRow {
        name: "styled",
        ty: "feature",
        default: "OFF",
        desc: "Opt-in Adoreka Design System CSS layers (or per-pillar ui-styled, charts-styled, data-grid-styled).",
    },
    PropRow {
        name: "full",
        ty: "feature",
        default: "OFF",
        desc: "Enables every pillar and opt-in styled layer available in the current adoreka-kit release.",
    },
];

const QUICKSTART_CODE: &str = r#"use dioxus::prelude::*;
use adoreka_kit::prelude::*;

#[component]
fn App() -> Element {
    let series = vec![ChartSeries::new(
        "Revenue",
        vec![
            DataPoint::new("Q1", 120.0),
            DataPoint::new("Q2", 185.0),
            DataPoint::new("Q3", 240.0),
        ],
    )];

    rsx! {
        chart::Root {
            kind: ChartKind::Area,
            series,
            chart::Canvas {}
            chart::Tooltip {}
        }
    }
}"#;

/// Getting Started & Quickstart documentation page.
#[component]
pub fn OverviewPage() -> Element {
    rsx! {
        section { id: "intro", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Getting Started",
                title: "Adoreka Kit Overview",
                description: "One feature-gated Rust umbrella crate uniting Charts, 3D WorldMap, UI Components, and Data Grid for Dioxus 0.8.",
            }
            Callout {
                kind: CalloutKind::Info,
                title: "Modular Standalone Crates",
                "Every pillar lives in its own focused repository and publishes independently to crates.io. Use adoreka-kit for one-line installation or depend directly on adoreka-charts."
            }
        }

        section { id: "quickstart", class: "dx-doc-section",
            h2 { "Quickstart" }
            CodeBlock {
                title: "src/main.rs",
                code: QUICKSTART_CODE,
            }
        }
    }
}

/// Cargo Feature Flags documentation page.
#[component]
pub fn FeatureFlagsPage() -> Element {
    rsx! {
        section { id: "features", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Getting Started",
                title: "Cargo Feature Flags",
                description: "Enable only the pillars or fine-grained chart modules your app needs to keep compile times and WASM bundle sizes lean.",
            }
            PropsTable { rows: FEATURE_ROWS }
        }
    }
}

/// Engineering Standards & Ecosystem Roadmap documentation page.
#[component]
pub fn ArchitecturePage() -> Element {
    rsx! {
        section { id: "standards", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Ecosystem Governance",
                title: "Day-One Engineering Standards",
                description: "Strict Rust & AI-agent guardrails enforced automatically on every pull request.",
            }
            p {
                "Every pull request — human or AI-assisted — is gated by "
                code { "AGENTS.md" }
                " and automated CI checks: "
                code { "#![forbid(unsafe_code)]" }
                ", zero "
                code { ".unwrap()" }
                " / "
                code { ".expect()" }
                " / "
                code { "panic!()" }
                ", zero JS eval, zero "
                code { ".leak()" }
                " inside component renders, strict "
                code { "clippy::pedantic" }
                ", "
                code { "cargo-deny" }
                " supply-chain checks, and max 3 live charts per docs page."
            }
        }

        section { id: "roadmap", class: "dx-doc-section",
            h2 { "Ecosystem Roadmap" }
            p {
                "Phase 1 ships the umbrella crate, fine-grained Charts + 3D WorldMap, and unified docs hub. Phase 2 wires "
                code { "adoreka-headless" }
                " and "
                code { "adoreka-components" }
                ". Phase 3 introduces the virtualized "
                code { "adoreka-grid" }
                " engine."
            }
        }
    }
}
