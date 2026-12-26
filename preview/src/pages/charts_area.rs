//! Modular Charts Page 1: Area & Stacked Area (1 live interactive stage).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const AREA_STYLED_CODE: &str = r#"div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::StackedArea,
        renderer: RendererMode::Auto,
        series,
        y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
        chart::Header {
            chart::Title { "Monthly Recurring Revenue" }
            chart::Legend {}
        }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;

const AREA_HEADLESS_CODE: &str = r#"chart::Root {
    kind: ChartKind::StackedArea,
    renderer: RendererMode::Auto,
    series,
    y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
    chart::Header {
        chart::Title { "Monthly Recurring Revenue" }
        chart::Legend {}
    }
    chart::Canvas {}
    chart::Tooltip {}
}"#;

/// Area & Stacked Area documentation page.
#[component]
pub fn ChartsAreaPage() -> Element {
    let mut stacked = use_signal(|| true);
    let mut styled = use_signal(|| true);
    let is_stacked = *stacked.read();
    let is_styled = *styled.read();

    let series = vec![
        ChartSeries::new(
            "Subscriptions",
            vec![
                DataPoint::new("Jan", 110.0),
                DataPoint::new("Feb", 138.0),
                DataPoint::new("Mar", 162.0),
                DataPoint::new("Apr", 195.0),
                DataPoint::new("May", 224.0),
                DataPoint::new("Jun", 268.0),
            ],
        ),
        ChartSeries::new(
            "Enterprise",
            vec![
                DataPoint::new("Jan", 65.0),
                DataPoint::new("Feb", 82.0),
                DataPoint::new("Mar", 94.0),
                DataPoint::new("Apr", 128.0),
                DataPoint::new("May", 156.0),
                DataPoint::new("Jun", 192.0),
            ],
        ),
    ];

    rsx! {
        section { id: "area-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Cartesian",
                title: "Area & Stacked Area",
                description: "Smooth monotone-spline area charts with adaptive SVG/Canvas2D rendering, interactive tooltips, and opt-in styling.",
            }
        }

        section { id: "area-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Area Chart Stage",
                code: AREA_STYLED_CODE,
                headless_code: Some(AREA_HEADLESS_CODE),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Mode"),
                        DemoControlButton {
                            active: is_stacked,
                            on_click: move |()| stacked.set(true),
                            label: "Stacked Area",
                        }
                        DemoControlButton {
                            active: !is_stacked,
                            on_click: move |()| stacked.set(false),
                            label: "Overlaid Area",
                        }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind: if is_stacked { ChartKind::StackedArea } else { ChartKind::Area },
                        renderer: RendererMode::Auto,
                        series,
                        y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
                        chart::Header {
                            chart::Title { "Monthly Recurring Revenue" }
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
