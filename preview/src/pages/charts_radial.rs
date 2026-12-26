//! Modular Charts Page 4: Donut, Pie, `RadialBar` & Radar (1 live stage).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::snippets::chart_snippets;
use crate::docs_components::ChartReferenceSections;

/// All 4 polar variants: Donut, Pie, `RadialBar`, and Radar.
#[component]
pub fn ChartsRadialPage() -> Element {
    let mut mode = use_signal(|| "donut");
    let mut styled = use_signal(|| true);

    let cur = *mode.read();
    let is_styled = *styled.read();
    let kind = match cur {
        "pie" => ChartKind::Pie,
        "radial" => ChartKind::RadialBar,
        "radar" => ChartKind::Radar,
        _ => ChartKind::Donut,
    };
    let (styled_code, headless_code) = chart_snippets(kind);

    let series = radial_series(kind);
    let center_label = match kind {
        ChartKind::Donut => "100%".to_string(),
        ChartKind::RadialBar => "84%".to_string(),
        _ => String::new(),
    };
    let center_sublabel = match kind {
        ChartKind::Donut => "Mix".to_string(),
        ChartKind::RadialBar => "Target".to_string(),
        _ => String::new(),
    };
    let title = match kind {
        ChartKind::Pie => "Acquisition Share",
        ChartKind::RadialBar => "SLA Attainment Gauge",
        ChartKind::Radar => "Platform Capability Matrix",
        _ => "Acquisition Channels",
    };

    rsx! {
        section { id: "radial-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Polar & Radial (4 variants)",
                title: "Donut, Pie, RadialBar & Radar",
                description: "Proportional slices, semi-circle KPI gauges, and multi-axis polar spider charts rendered in pure-Rust SVG.",
            }
        }

        section { id: "radial-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Polar & Radial Stage",
                code: styled_code,
                headless_code: Some(headless_code),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Kind"),
                        DemoControlButton { active: cur == "donut", on_click: move |()| mode.set("donut"), label: "Donut" }
                        DemoControlButton { active: cur == "pie", on_click: move |()| mode.set("pie"), label: "Pie" }
                        DemoControlButton { active: cur == "radial", on_click: move |()| mode.set("radial"), label: "RadialBar" }
                        DemoControlButton { active: cur == "radar", on_click: move |()| mode.set("radar"), label: "Radar" }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind,
                        inner_radius: 0.62,
                        radial_semi: true,
                        center_label,
                        center_sublabel,
                        series,
                        chart::Header {
                            chart::Title { "{title}" }
                            chart::Legend {}
                        }
                        chart::Canvas {}
                        chart::Tooltip {}
                    }
                }
            }
        }

        ChartReferenceSections {}
    }
}

fn radial_series(kind: ChartKind) -> Vec<ChartSeries> {
    if kind == ChartKind::Radar {
        return vec![
            ChartSeries::new(
                "Adoreka Kit",
                vec![
                    DataPoint::new("Speed", 94.0),
                    DataPoint::new("A11y", 96.0),
                    DataPoint::new("Headless", 98.0),
                    DataPoint::new("WASM", 95.0),
                    DataPoint::new("Safety", 99.0),
                ],
            ),
            ChartSeries::new(
                "JS Wrapper",
                vec![
                    DataPoint::new("Speed", 68.0),
                    DataPoint::new("A11y", 72.0),
                    DataPoint::new("Headless", 58.0),
                    DataPoint::new("WASM", 45.0),
                    DataPoint::new("Safety", 62.0),
                ],
            ),
        ];
    }

    vec![ChartSeries::new(
        "Share",
        vec![
            DataPoint::new("Direct", 42.0),
            DataPoint::new("Organic", 28.0),
            DataPoint::new("Referral", 18.0),
            DataPoint::new("Social", 12.0),
        ],
    )]
}
