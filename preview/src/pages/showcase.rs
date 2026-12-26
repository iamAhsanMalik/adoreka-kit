//! Flagship Showcase page combining KPI metrics with a live Revenue chart (max 1 live chart).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const SHOWCASE_METRICS: &[MetricItem] = &[
    MetricItem {
        value: "$268K",
        label: "Monthly Recurring Revenue",
        detail: Some("+18.4% MoM"),
    },
    MetricItem {
        value: "99.96%",
        label: "Global API Uptime",
        detail: Some("Trailing 90 days"),
    },
    MetricItem {
        value: "177",
        label: "Regions Monitored",
        detail: Some("Natural Earth 110m"),
    },
];

const SHOWCASE_STYLED_CODE: &str = r#"div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Area,
        renderer: RendererMode::Auto,
        series,
        y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
        reference_lines: vec![ReferenceLine::new(250.0).with_label("Q2 Target")],
        chart::Header {
            chart::Title { "Net MRR Trajectory" }
            chart::Legend {}
        }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;

const SHOWCASE_HEADLESS_CODE: &str = r#"chart::Root {
    kind: ChartKind::Area,
    renderer: RendererMode::Auto,
    series,
    y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
    reference_lines: vec![ReferenceLine::new(250.0).with_label("Q2 Target")],
    chart::Header {
        chart::Title { "Net MRR Trajectory" }
        chart::Legend {}
    }
    chart::Canvas {}
    chart::Tooltip {}
}"#;

/// Flagship `SaaS` Analytics Showcase page.
#[component]
pub fn ShowcasePage() -> Element {
    let mut styled = use_signal(|| true);
    let is_styled = *styled.read();

    let series = vec![ChartSeries::new(
        "Net MRR",
        vec![
            DataPoint::new("Jan", 142.0),
            DataPoint::new("Feb", 168.0),
            DataPoint::new("Mar", 191.0),
            DataPoint::new("Apr", 215.0),
            DataPoint::new("May", 242.0),
            DataPoint::new("Jun", 268.0),
        ],
    )];

    rsx! {
        section { id: "showcase-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Showcase · Reference App",
                title: "Executive SaaS Analytics Deck",
                description: "A live composition built purely with adoreka-kit and dx-docs-kit — zero JavaScript chart wrappers, layered opt-in styling.",
            }
            MetricStrip { items: SHOWCASE_METRICS }
        }

        section { id: "showcase-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Executive Revenue Stage",
                code: SHOWCASE_STYLED_CODE,
                headless_code: Some(SHOWCASE_HEADLESS_CODE),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind: ChartKind::Area,
                        renderer: RendererMode::Auto,
                        series,
                        y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
                        reference_lines: vec![ReferenceLine::new(250.0).with_label("Q2 Target")],
                        chart::Header {
                            chart::Title { "Net MRR Trajectory" }
                            chart::Legend {}
                        }
                        chart::Canvas {}
                        chart::Tooltip {}
                    }
                }
            }
        }
    }
}
