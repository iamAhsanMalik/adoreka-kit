//! Modular Charts Page 3: Bar & Stacked Bar (1 live interactive stage).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const BAR_STYLED_CODE: &str = r#"div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Bar,
        series,
        chart::Header {
            chart::Title { "Regional Sales by Channel" }
            chart::Legend {}
        }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;

const BAR_HEADLESS_CODE: &str = r#"chart::Root {
    kind: ChartKind::Bar,
    series,
    chart::Header {
        chart::Title { "Regional Sales by Channel" }
        chart::Legend {}
    }
    chart::Canvas {}
    chart::Tooltip {}
}"#;

/// Bar & Stacked Bar documentation page.
#[component]
pub fn ChartsBarPage() -> Element {
    let mut mode = use_signal(|| "grouped");
    let mut styled = use_signal(|| true);
    let cur = *mode.read();
    let is_styled = *styled.read();

    let kind = match cur {
        "stacked" => ChartKind::StackedBar,
        "horizontal" => ChartKind::HorizontalBar,
        _ => ChartKind::Bar,
    };

    let series = vec![
        ChartSeries::new(
            "Online",
            vec![
                DataPoint::new("KL", 420.0),
                DataPoint::new("SG", 510.0),
                DataPoint::new("Penang", 290.0),
                DataPoint::new("JB", 340.0),
            ],
        ),
        ChartSeries::new(
            "Retail POS",
            vec![
                DataPoint::new("KL", 280.0),
                DataPoint::new("SG", 310.0),
                DataPoint::new("Penang", 190.0),
                DataPoint::new("JB", 220.0),
            ],
        ),
    ];

    rsx! {
        section { id: "bar-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Cartesian",
                title: "Bar, Stacked & Horizontal Bar",
                description: "Categorical comparisons supporting grouped, stacked, horizontal, diverging, and waterfall layouts.",
            }
        }

        section { id: "bar-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Bar Chart Stage",
                code: BAR_STYLED_CODE,
                headless_code: Some(BAR_HEADLESS_CODE),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Variant"),
                        DemoControlButton {
                            active: cur == "grouped",
                            on_click: move |()| mode.set("grouped"),
                            label: "Grouped",
                        }
                        DemoControlButton {
                            active: cur == "stacked",
                            on_click: move |()| mode.set("stacked"),
                            label: "Stacked",
                        }
                        DemoControlButton {
                            active: cur == "horizontal",
                            on_click: move |()| mode.set("horizontal"),
                            label: "Horizontal",
                        }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind,
                        series,
                        chart::Header {
                            chart::Title { "Regional Sales by Channel" }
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
