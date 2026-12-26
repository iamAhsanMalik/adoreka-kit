//! Modular Charts Page 2: Line, Scatter & Sparkline (1 live stage).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::snippets::chart_snippets;
use crate::docs_components::ChartReferenceSections;

/// Line, Scatter & Sparkline documentation page.
#[component]
pub fn ChartsLinePage() -> Element {
    let mut mode = use_signal(|| "line");
    let mut gap_on = use_signal(|| false);
    let mut styled = use_signal(|| true);

    let cur = *mode.read();
    let inject_gap = *gap_on.read();
    let is_styled = *styled.read();

    let kind = match cur {
        "scatter" => ChartKind::Scatter,
        "sparkline" => ChartKind::Sparkline,
        _ => ChartKind::Line,
    };
    let (styled_code, headless_code) = chart_snippets(kind);

    let series = line_series(kind, inject_gap);
    let ref_lines = if kind == ChartKind::Line {
        vec![ReferenceLine::new(200.0).with_label("SLA Target $200k")]
    } else {
        Vec::new()
    };
    let title = match kind {
        ChartKind::Scatter => "API Latency Distribution (ms)",
        ChartKind::Sparkline => "Inline KPI Sparkline",
        _ => "GMV Telemetry & Missing-Data Gap Handling",
    };

    rsx! {
        section { id: "line-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Cartesian (3 variants)",
                title: "Line, Scatter & Sparkline",
                description: "Multi-series trend lines with SLA reference lines and NaN gap splitting, scatter distributions, and compact sparklines.",
            }
        }

        section { id: "line-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Line, Scatter & Sparkline Stage",
                code: styled_code,
                headless_code: Some(headless_code),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Kind"),
                        DemoControlButton { active: cur == "line", on_click: move |()| mode.set("line"), label: "Line" }
                        DemoControlButton { active: cur == "scatter", on_click: move |()| mode.set("scatter"), label: "Scatter" }
                        DemoControlButton { active: cur == "sparkline", on_click: move |()| mode.set("sparkline"), label: "Sparkline" }
                    }
                    if kind == ChartKind::Line {
                        DemoControlGroup {
                            label: Some("NaN Gap"),
                            DemoControlButton { active: !inject_gap, on_click: move |()| gap_on.set(false), label: "Continuous" }
                            DemoControlButton { active: inject_gap, on_click: move |()| gap_on.set(true), label: "Split Gap" }
                        }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind,
                        curve: CurveKind::Monotone,
                        show_dots: kind == ChartKind::Line,
                        series,
                        reference_lines: ref_lines,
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

fn line_series(kind: ChartKind, inject_gap: bool) -> Vec<ChartSeries> {
    if kind == ChartKind::Scatter {
        return vec![
            ChartSeries::new(
                "Edge p95",
                vec![
                    DataPoint::new("S1", 28.0),
                    DataPoint::new("S2", 42.0),
                    DataPoint::new("S3", 35.0),
                    DataPoint::new("S4", 68.0),
                    DataPoint::new("S5", 51.0),
                    DataPoint::new("S6", 74.0),
                ],
            ),
            ChartSeries::new(
                "Origin p95",
                vec![
                    DataPoint::new("S1", 92.0),
                    DataPoint::new("S2", 118.0),
                    DataPoint::new("S3", 104.0),
                    DataPoint::new("S4", 146.0),
                    DataPoint::new("S5", 129.0),
                    DataPoint::new("S6", 158.0),
                ],
            ),
        ];
    }

    vec![ChartSeries::new(
        "GMV ($k)",
        vec![
            DataPoint::new("Jan", 118.0),
            DataPoint::new("Feb", 136.0),
            DataPoint::new("Mar", 162.0),
            DataPoint::new("Apr", if inject_gap { f64::NAN } else { 154.0 }),
            DataPoint::new("May", 192.0),
            DataPoint::new("Jun", 228.0),
            DataPoint::new("Jul", 256.0),
        ],
    )]
}
