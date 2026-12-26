//! Modular Charts Page 3: Bar, Stacked, Horizontal, Diverging & Waterfall (1 live stage).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::snippets::chart_snippets;
use crate::docs_components::ChartReferenceSections;

/// All 5 bar variants: Grouped, Stacked, Horizontal, Diverging, and Waterfall.
#[component]
pub fn ChartsBarPage() -> Element {
    let mut mode = use_signal(|| "grouped");
    let mut styled = use_signal(|| true);

    let cur = *mode.read();
    let is_styled = *styled.read();
    let kind = match cur {
        "stacked" => ChartKind::StackedBar,
        "horizontal" => ChartKind::HorizontalBar,
        "diverging" => ChartKind::DivergingBar,
        "waterfall" => ChartKind::Waterfall,
        _ => ChartKind::Bar,
    };
    let (styled_code, headless_code) = chart_snippets(kind);

    let series = bar_series(kind);
    let totals = if kind == ChartKind::Waterfall { vec![0, 5] } else { Vec::new() };
    let title = match kind {
        ChartKind::DivergingBar => "Net Expansion vs. Churn ($k)",
        ChartKind::Waterfall => "Quarterly P&L Bridge ($k)",
        ChartKind::HorizontalBar => "Ranked Regional Sales",
        ChartKind::StackedBar => "Stacked Revenue by Channel",
        _ => "Regional Sales by Channel",
    };

    rsx! {
        section { id: "bar-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Cartesian (5 variants)",
                title: "Bar, Diverging & Waterfall",
                description: "Grouped, stacked, horizontal leaderboard, zero-baseline diverging, and cumulative P&L waterfall bridge charts.",
            }
        }

        section { id: "bar-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Bar & Waterfall Stage",
                code: styled_code,
                headless_code: Some(headless_code),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Variant"),
                        DemoControlButton { active: cur == "grouped", on_click: move |()| mode.set("grouped"), label: "Grouped" }
                        DemoControlButton { active: cur == "stacked", on_click: move |()| mode.set("stacked"), label: "Stacked" }
                        DemoControlButton { active: cur == "horizontal", on_click: move |()| mode.set("horizontal"), label: "Horizontal" }
                        DemoControlButton { active: cur == "diverging", on_click: move |()| mode.set("diverging"), label: "Diverging" }
                        DemoControlButton { active: cur == "waterfall", on_click: move |()| mode.set("waterfall"), label: "Waterfall" }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind,
                        series,
                        waterfall_totals: totals,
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

fn bar_series(kind: ChartKind) -> Vec<ChartSeries> {
    match kind {
        ChartKind::DivergingBar => vec![
            ChartSeries::new(
                "Expansion",
                vec![
                    DataPoint::new("Q1", 84.0),
                    DataPoint::new("Q2", 112.0),
                    DataPoint::new("Q3", 96.0),
                    DataPoint::new("Q4", 138.0),
                ],
            ),
            ChartSeries::new(
                "Churn",
                vec![
                    DataPoint::new("Q1", -28.0),
                    DataPoint::new("Q2", -19.0),
                    DataPoint::new("Q3", -34.0),
                    DataPoint::new("Q4", -22.0),
                ],
            ),
        ],
        ChartKind::Waterfall => vec![ChartSeries::new(
            "Bridge",
            vec![
                DataPoint::new("Start", 420.0),
                DataPoint::new("New ARR", 145.0),
                DataPoint::new("Expansion", 68.0),
                DataPoint::new("Churn", -54.0),
                DataPoint::new("Refunds", -21.0),
                DataPoint::new("Ending", 558.0),
            ],
        )],
        _ => vec![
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
        ],
    }
}
