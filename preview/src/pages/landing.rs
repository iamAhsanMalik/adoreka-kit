//! Flagship marketing landing page rendered inside `DocsShell` (`ShellMode::Landing`).

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use super::landing_hero::HeroLivePreview;
use super::landing_slides::PillarSlideshow;

const METRICS: &[MetricItem] = &[
    MetricItem {
        value: "1 Crate",
        label: "Feature-gated umbrella",
        detail: Some("Zero git deps on crates.io"),
    },
    MetricItem {
        value: "16+",
        label: "Pure-Rust chart kinds",
        detail: Some("SVG & Canvas2D renderers"),
    },
    MetricItem {
        value: "177",
        label: "Natural Earth countries",
        detail: Some("3D Globe & 2D Flat map"),
    },
    MetricItem {
        value: "0",
        label: "unsafe & JS eval",
        detail: Some("Enforced in CI & clippy"),
    },
];

const BUILT_WITH_CATEGORIES: &[&str] = &["Charts", "UI", "Docs", "Ecosystem"];

const BUILT_WITH: &[BuiltWithItem] = &[
    BuiltWithItem {
        name: "adoreka-charts",
        category: "Charts",
        description: "SVG + Canvas2D charts, financial indicators, and 3D Globe powering the charts pillar.",
        href: "https://iamahsanmalik.github.io/adoreka-kit/#/charts",
        repo_url: Some("https://github.com/iamAhsanMalik/adoreka-charts"),
        badge: Some("v0.1 Live"),
    },
    BuiltWithItem {
        name: "dioxus-ui",
        category: "UI",
        description: "Headless & styled Dioxus 0.8 primitives synced continuously with upstream Dioxus components.",
        href: "https://iamahsanmalik.github.io/adoreka-kit/#/ui",
        repo_url: Some("https://github.com/iamAhsanMalik/dioxus-ui"),
        badge: Some("Soon"),
    },
    BuiltWithItem {
        name: "dx-docs-kit",
        category: "Docs",
        description: "Pure-Rust Dioxus documentation shell with multi-package navigation and interactive demo stages.",
        href: "https://iamahsanmalik.github.io/docs-kit/",
        repo_url: Some("https://github.com/iamAhsanMalik/docs-kit"),
        badge: Some("Official"),
    },
    BuiltWithItem {
        name: "adoreka-kit",
        category: "Ecosystem",
        description: "All-in-one feature-gated umbrella crate uniting Charts, UI, Data Grid, and flagship standards.",
        href: "https://iamahsanmalik.github.io/adoreka-kit/",
        repo_url: Some("https://github.com/iamAhsanMalik/adoreka-kit"),
        badge: Some("Flagship"),
    },
];

/// Flagship landing page for `adoreka-kit`.
#[component]
pub fn LandingPage(on_navigate: EventHandler<&'static str>) -> Element {
    rsx! {
        LandingHero {
            eyebrow: Some("Rust Edition 2024 · Dioxus 0.8 · Zero unsafe"),
            title: "The flagship UI, Charts & Data Grid kit for Dioxus.",
            description: "Install one feature-gated crate. Compose pure-Rust charts, 3D geospatial maps, headless UI primitives, and virtualized data grids without JS wrappers.",
            command: Some("cargo add adoreka-kit --features charts-full"),
            primary_label: "Explore Documentation →",
            on_primary: move |()| on_navigate.call("getting-started"),
            secondary_label: Some("Live Charts"),
            on_secondary: Some(EventHandler::new(move |()| on_navigate.call("charts-area"))),
            preview: Some(rsx! { HeroLivePreview {} }),
        }

        MetricStrip { items: METRICS }
        PillarSlideshow { on_navigate }
        WhyRustSection {}

        section { class: "ak-landing-section", "aria-label": "Ecosystem crates",
            div { class: "ak-section-head",
                span { class: "ak-eyebrow", "Ecosystem Crates" }
                h2 { class: "ak-section-title", "Modular standalone crates, one unified umbrella." }
                p { class: "ak-section-desc",
                    "Install adoreka-kit for everything in one place, or depend directly on any standalone crate below."
                }
            }
            BuiltWithGrid {
                categories: BUILT_WITH_CATEGORIES,
                items: BUILT_WITH,
            }
        }

        SponsorsSection {}
    }
}

#[component]
fn WhyRustSection() -> Element {
    rsx! {
        section { class: "ak-landing-section", "aria-label": "Why pure Rust for Dioxus",
            div { class: "ak-section-head",
                span { class: "ak-eyebrow", "Why Adoreka Kit" }
                h2 { class: "ak-section-title", "Built for production Dioxus 0.8 apps, not JS wrappers." }
            }
            div { class: "ak-compare-grid",
                div { class: "ak-compare-card",
                    strong { "Zero JavaScript Wrappers" }
                    span { "No npm build pipeline, no Chart.js/ECharts bridge overhead, and zero document::eval calls." }
                }
                div { class: "ak-compare-card",
                    strong { "Headless-First by Default" }
                    span { "Zero CSS overhead unless you opt into styled or *-styled with conflict-free CSS @layer tokens." }
                }
                div { class: "ak-compare-card",
                    strong { "Strict Rust & AI Guardrails" }
                    span { "#![forbid(unsafe_code)], denied unwrap/expect/panic, cargo-deny supply-chain checks, and 350-line file caps." }
                }
                div { class: "ak-compare-card",
                    strong { "Multi-Language & RTL Ready" }
                    span { "Built-in English, Urdu (RTL), and Spanish shell localization with deep-linked shareable URLs." }
                }
            }
        }
    }
}

#[component]
fn SponsorsSection() -> Element {
    rsx! {
        section { class: "ak-landing-section", "aria-label": "Sponsors and backers",
            div { class: "ak-sponsor-box",
                div { class: "ak-section-head",
                    span { class: "ak-eyebrow", "Open Source Sustainability" }
                    h2 { class: "ak-section-title", "Sponsor Adoreka Kit" }
                    p { class: "ak-section-desc",
                        "Adoreka Kit is dual-licensed under MIT and Apache-2.0. Sponsorships fund dedicated engineering time for Charts, Headless UI, and the 100K-row Data Grid."
                    }
                }
                div { class: "ak-sponsor-tiers",
                    div { class: "ak-sponsor-tier",
                        span { class: "ak-sponsor-tier-name", "Community Backer" }
                        span { class: "ak-sponsor-tier-desc", "Support weekly Dioxus 0.8 releases and get listed in CONTRIBUTORS & README." }
                    }
                    div { class: "ak-sponsor-tier",
                        span { class: "ak-sponsor-tier-name", "Startup Sponsor" }
                        span { class: "ak-sponsor-tier-desc", "Your company logo on the Adoreka Kit landing page, docs rail, and prioritized issues." }
                    }
                    div { class: "ak-sponsor-tier",
                        span { class: "ak-sponsor-tier-name", "Enterprise Partner" }
                        span { class: "ak-sponsor-tier-desc", "Direct architecture guidance, custom chart/grid primitives, and commercial SLA support." }
                    }
                }
                div { class: "ak-sponsor-actions",
                    a {
                        class: "ak-sponsor-btn",
                        href: "https://github.com/sponsors/iamAhsanMalik",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "♥ Sponsor on GitHub"
                    }
                    a {
                        class: "ak-sponsor-btn ak-sponsor-btn--ghost",
                        href: "https://github.com/iamAhsanMalik/adoreka-kit",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "★ Star on GitHub"
                    }
                }
            }
        }
    }
}
