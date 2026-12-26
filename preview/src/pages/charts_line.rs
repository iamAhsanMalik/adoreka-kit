//! Modular Charts Page 2: Line & Sparkline (1 live interactive stage).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const LINE_STYLED_CODE: &str = r#"div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Line,
        series,
        reference_lines: vec![ReferenceLine::new(99.5).with_label("SLA 99.5%")],
        chart::Header {
            chart::Title { "API Availability" }
            chart::Legend {}
        }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;

const LINE_HEADLESS_CODE: &str = r#"chart::Root {
    kind: ChartKind::Line,
    series,
    reference_lines: vec![ReferenceLine::new(99.5).with_label("SLA 99.5%")],
    chart::Canvas {}
    chart::Tooltip {}
}"#;

/// Line & Sparkline documentation page.
#[component]
pub fn ChartsLinePage() -> Element {
    let mut sparkline = use_signal(|| false);
    let mut styled = use_signal(|| true);
    let is_spark = *sparkline.read();
    let is_styled = *styled.read();

    let series = vec![ChartSeries::new(
        "Uptime %",
        vec![
            DataPoint::new("Mon", 99.4),
            DataPoint::new("Tue", 99.8),
            DataPoint::new("Wed", 99.7),
            DataPoint::new("Thu", 99.95),
            DataPoint::new("Fri", 99.9),
            DataPoint::new("Sat", 99.98),
        ],
    )];

    rsx! {
        section { id: "line-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Cartesian",
                title: "Line & Sparkline",
                description: "High-precision line charts with SLA reference lines and compact sparklines for dense KPI cards.",
            }
        }

        section { id: "line-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Line & Sparkline Stage",
                code: LINE_STYLED_CODE,
                headless_code: Some(LINE_HEADLESS_CODE),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Kind"),
                        DemoControlButton {
                            active: !is_spark,
                            on_click: move |()| sparkline.set(false),
                            label: "Line",
                        }
                        DemoControlButton {
                            active: is_spark,
                            on_click: move |()| sparkline.set(true),
                            label: "Sparkline",
                        }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind: if is_spark { ChartKind::Sparkline } else { ChartKind::Line },
                        series,
                        reference_lines: vec![ReferenceLine::new(99.5).with_label("SLA 99.5%")],
                        chart::Header {
                            chart::Title { "API Availability" }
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
