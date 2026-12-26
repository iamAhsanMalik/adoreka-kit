//! Modular Charts Page 1: Area, Stacked Area & 100% Expanded (1 live stage).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::snippets::chart_snippets;
use crate::docs_components::ChartReferenceSections;

/// Area, Stacked Area & 100% Expanded documentation page.
#[component]
pub fn ChartsAreaPage() -> Element {
    let mut mode = use_signal(|| "stacked");
    let mut curve_linear = use_signal(|| false);
    let mut styled = use_signal(|| true);

    let cur = *mode.read();
    let is_linear = *curve_linear.read();
    let is_styled = *styled.read();

    let kind = match cur {
        "area" => ChartKind::Area,
        "expanded" => ChartKind::StackedAreaExpanded,
        _ => ChartKind::StackedArea,
    };
    let (styled_code, headless_code) = chart_snippets(kind);

    let series = area_series(kind);
    let formatter = if kind == ChartKind::StackedAreaExpanded {
        ValueFormatter::new(|v| format!("{v:.0}%"))
    } else {
        ValueFormatter::new(|v| format!("${v:.0}k"))
    };
    let title = match kind {
        ChartKind::Area => "Operating Cash Flow vs. Cloud Spend",
        ChartKind::StackedAreaExpanded => "100% Normalized Channel Mix",
        _ => "Cumulative ARR by Segment",
    };

    rsx! {
        section { id: "area-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Cartesian (3 variants)",
                title: "Area, Stacked & Expanded",
                description: "Monotone or linear area charts with peak callouts, NaN gap splitting, and 100% expanded channel mix.",
            }
        }

        section { id: "area-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Area Chart Stage",
                code: styled_code,
                headless_code: Some(headless_code),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Variant"),
                        DemoControlButton { active: cur == "stacked", on_click: move |()| mode.set("stacked"), label: "Stacked" }
                        DemoControlButton { active: cur == "area", on_click: move |()| mode.set("area"), label: "Overlaid" }
                        DemoControlButton { active: cur == "expanded", on_click: move |()| mode.set("expanded"), label: "100% Mix" }
                    }
                    DemoControlGroup {
                        label: Some("Curve"),
                        DemoControlButton { active: !is_linear, on_click: move |()| curve_linear.set(false), label: "Monotone" }
                        DemoControlButton { active: is_linear, on_click: move |()| curve_linear.set(true), label: "Linear" }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind,
                        curve: if is_linear { CurveKind::Linear } else { CurveKind::Monotone },
                        renderer: RendererMode::Auto,
                        series,
                        y_formatter: Some(formatter),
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

fn area_series(kind: ChartKind) -> Vec<ChartSeries> {
    if kind == ChartKind::StackedAreaExpanded {
        return vec![
            ChartSeries::new(
                "Web",
                vec![
                    DataPoint::new("Jan", 48.0),
                    DataPoint::new("Feb", 45.0),
                    DataPoint::new("Mar", 42.0),
                    DataPoint::new("Apr", 39.0),
                    DataPoint::new("May", 36.0),
                ],
            ),
            ChartSeries::new(
                "Mobile",
                vec![
                    DataPoint::new("Jan", 34.0),
                    DataPoint::new("Feb", 37.0),
                    DataPoint::new("Mar", 40.0),
                    DataPoint::new("Apr", 43.0),
                    DataPoint::new("May", 46.0),
                ],
            ),
            ChartSeries::new(
                "POS Terminal",
                vec![
                    DataPoint::new("Jan", 18.0),
                    DataPoint::new("Feb", 18.0),
                    DataPoint::new("Mar", 18.0),
                    DataPoint::new("Apr", 18.0),
                    DataPoint::new("May", 18.0),
                ],
            ),
        ];
    }

    vec![
        ChartSeries::new(
            "Enterprise",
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
            "Self-Serve",
            vec![
                DataPoint::new("Jan", 65.0),
                DataPoint::new("Feb", 82.0),
                DataPoint::new("Mar", 94.0),
                DataPoint::new("Apr", 128.0),
                DataPoint::new("May", 156.0),
                DataPoint::new("Jun", 192.0),
            ],
        ),
    ]
}
