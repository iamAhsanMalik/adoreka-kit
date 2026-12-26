//! Modular Charts Page 4: Donut & Radar (1 live interactive stage).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const RADIAL_STYLED_CODE: &str = r#"div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Donut,
        series,
        chart::Header {
            chart::Title { "Acquisition Channels" }
            chart::Legend {}
        }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;

const RADIAL_HEADLESS_CODE: &str = r#"chart::Root {
    kind: ChartKind::Donut,
    series,
    chart::Header {
        chart::Title { "Acquisition Channels" }
        chart::Legend {}
    }
    chart::Canvas {}
    chart::Tooltip {}
}"#;

/// Donut & Radar documentation page.
#[component]
pub fn ChartsRadialPage() -> Element {
    let mut radar = use_signal(|| false);
    let mut styled = use_signal(|| true);
    let is_radar = *radar.read();
    let is_styled = *styled.read();

    let series = vec![ChartSeries::new(
        "Share",
        vec![
            DataPoint::new("Direct", 42.0),
            DataPoint::new("Organic", 28.0),
            DataPoint::new("Referral", 18.0),
            DataPoint::new("Social", 12.0),
        ],
    )];

    rsx! {
        section { id: "radial-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Radial & Polar",
                title: "Donut & Radar",
                description: "Proportion and multi-axis polar charts rendered cleanly in pure-Rust SVG.",
            }
        }

        section { id: "radial-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Radial Chart Stage",
                code: RADIAL_STYLED_CODE,
                headless_code: Some(RADIAL_HEADLESS_CODE),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Kind"),
                        DemoControlButton {
                            active: !is_radar,
                            on_click: move |()| radar.set(false),
                            label: "Donut",
                        }
                        DemoControlButton {
                            active: is_radar,
                            on_click: move |()| radar.set(true),
                            label: "Radar",
                        }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind: if is_radar { ChartKind::Radar } else { ChartKind::Donut },
                        series,
                        chart::Header {
                            chart::Title { "Acquisition Channels" }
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
