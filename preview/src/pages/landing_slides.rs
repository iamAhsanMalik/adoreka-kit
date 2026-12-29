//! Interactive pillar slideshow rendered on the `adoreka-kit` landing page.

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const CHARTS_STYLED_SNIPPET: &str = r#"div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Area,
        renderer: RendererMode::Auto,
        series,
        y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
        chart::Header {
            chart::Title { "Live WASM Area Chart" }
            chart::Legend {}
        }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;

const CHARTS_HEADLESS_SNIPPET: &str = r#"chart::Root {
    kind: ChartKind::Area,
    renderer: RendererMode::Auto,
    series,
    y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
    chart::Header {
        chart::Title { "Live WASM Area Chart" }
        chart::Legend {}
    }
    chart::Canvas {}
    chart::Tooltip {}
}"#;

const UI_SNIPPET: &str = r#"# Headless only (zero CSS bytes)
adoreka-kit = { version = "0.1", default-features = false, features = ["ui"] }

# Opt-in Adoreka Design System (@layer adoreka.components)
adoreka-kit = { version = "0.1", default-features = false, features = ["ui-core", "ui-forms"] }"#;

const GRID_SNIPPET: &str = r#"# Virtualized 100K-row pure-Rust Data Grid
adoreka-kit = { version = "0.1", default-features = false, features = ["data-grid"] }"#;

const ARCH_SNIPPET: &str = r#"# Fine-grained chart selection (minimal WASM size)
adoreka-kit = { version = "0.1", default-features = false, features = ["charts-cartesian"] }
# Full charts + 177-country 3D WorldMap
adoreka-kit = { version = "0.1", features = ["charts-full"] }"#;

/// Interactive 4-pillar tabbed tour with live WASM `PreviewWindow`.
#[component]
pub fn PillarSlideshow(on_navigate: EventHandler<&'static str>) -> Element {
    let mut slide = use_signal(|| "charts");
    let active = *slide.read();

    rsx! {
        section { class: "ak-landing-section", "aria-label": "Interactive pillar showcase",
            div { class: "ak-section-head",
                span { class: "ak-eyebrow", "Interactive Pillar Tour" }
                h2 { class: "ak-section-title", "One umbrella crate, four production pillars." }
                p { class: "ak-section-desc",
                    "Switch tabs to preview live WASM rendering, headless-first Cargo features, and zero-JS architecture."
                }
            }

            div { class: "ak-slide-tabs", role: "tablist", "aria-label": "Ecosystem pillars",
                button {
                    r#type: "button",
                    role: "tab",
                    "aria-selected": if active == "charts" { "true" } else { "false" },
                    class: if active == "charts" { "ak-slide-tab ak-slide-tab--active" } else { "ak-slide-tab" },
                    onclick: move |_| slide.set("charts"),
                    "Charts & 3D Globe"
                }
                button {
                    r#type: "button",
                    role: "tab",
                    "aria-selected": if active == "ui" { "true" } else { "false" },
                    class: if active == "ui" { "ak-slide-tab ak-slide-tab--active" } else { "ak-slide-tab" },
                    onclick: move |_| slide.set("ui"),
                    "Headless + Styled UI"
                }
                button {
                    r#type: "button",
                    role: "tab",
                    "aria-selected": if active == "grid" { "true" } else { "false" },
                    class: if active == "grid" { "ak-slide-tab ak-slide-tab--active" } else { "ak-slide-tab" },
                    onclick: move |_| slide.set("grid"),
                    "100K-Row Data Grid"
                }
                button {
                    r#type: "button",
                    role: "tab",
                    "aria-selected": if active == "arch" { "true" } else { "false" },
                    class: if active == "arch" { "ak-slide-tab ak-slide-tab--active" } else { "ak-slide-tab" },
                    onclick: move |_| slide.set("arch"),
                    "Fine-Grained Features"
                }
            }

            PillarSlidePanel { active, on_navigate }
        }
    }
}

#[component]
fn PillarSlidePanel(active: &'static str, on_navigate: EventHandler<&'static str>) -> Element {
    let mut styled = use_signal(|| true);
    let is_styled = *styled.read();

    let live_series = vec![ChartSeries::new(
        "ARR Growth",
        vec![
            DataPoint::new("Q1", 120.0),
            DataPoint::new("Q2", 185.0),
            DataPoint::new("Q3", 242.0),
            DataPoint::new("Q4", 318.0),
        ],
    )];

    rsx! {
        div { class: "ak-slide-panel", role: "tabpanel",
            if active == "charts" {
                div { class: "ak-slide-stage",
                    PreviewWindow {
                        title: "Charts Pillar · Live WASM",
                        code: CHARTS_STYLED_SNIPPET,
                        headless_code: Some(CHARTS_HEADLESS_SNIPPET),
                        styled: Some(is_styled),
                        on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                        viewport_controls: false,
                        div {
                            class: if is_styled { "adoreka-styled" } else { "" },
                            style: "width: 100%;",
                            chart::Root {
                                kind: ChartKind::Area,
                                renderer: RendererMode::Auto,
                                series: live_series,
                                y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
                                chart::Header {
                                    chart::Title { "Live WASM Area Chart" }
                                    chart::Legend {}
                                }
                                chart::Canvas {}
                                chart::Tooltip {}
                            }
                        }
                    }
                }
                div { class: "ak-slide-copy",
                    h3 { "16+ Pure-Rust Charts + 177-Country 3D Globe" }
                    p { "Adaptive SVG & Canvas2D renderers, interactive tooltips, keyboard navigation, and OHLC financial indicators — zero JS bundles." }
                    ul { class: "ak-slide-points",
                        li { "• Toggle Styled vs. Headless directly in the window chrome" }
                        li { "• Fine-grained flags: charts-cartesian, charts-polar, charts-world-map" }
                        li { "• Direct deep-link: #/charts and #/charts/world-map" }
                    }
                    button {
                        r#type: "button",
                        class: "ak-slide-cta",
                        onclick: move |_| on_navigate.call("charts-area"),
                        "Open Charts Docs →"
                    }
                }
            } else if active == "ui" {
                CodeBlock { title: "Cargo.toml", code: UI_SNIPPET }
                div { class: "ak-slide-copy",
                    h3 { "Headless-First UI with Opt-In Layered Styling" }
                    p { "Every pillar ships zero CSS so Tailwind and custom design systems never fight specificity. Demo styles live strictly in the preview docs app." }
                    button {
                        r#type: "button",
                        class: "ak-slide-cta",
                        onclick: move |_| on_navigate.call("ui-overview"),
                        "Explore UI Pillar →"
                    }
                }
            } else if active == "grid" {
                CodeBlock { title: "Cargo.toml", code: GRID_SNIPPET }
                div { class: "ak-slide-copy",
                    h3 { "Zero-Allocation Viewport Virtualization" }
                    p { "Engineered for 100K+ rows at 60fps with multi-column sorting, filtering, pinned columns, and RFC-4180 CSV export." }
                    button {
                        r#type: "button",
                        class: "ak-slide-cta",
                        onclick: move |_| on_navigate.call("data-grid"),
                        "Read Data Grid Spec →"
                    }
                }
            } else {
                CodeBlock { title: "Cargo.toml", code: ARCH_SNIPPET }
                div { class: "ak-slide-copy",
                    h3 { "Compile Only What Your App Ships" }
                    p { "Every pillar and chart family is feature-gated with zero git dependencies on crates.io, MSRV 1.96.1, and cargo-deny verification." }
                    button {
                        r#type: "button",
                        class: "ak-slide-cta",
                        onclick: move |_| on_navigate.call("feature-flags"),
                        "View Feature Matrix →"
                    }
                }
            }
        }
    }
}
