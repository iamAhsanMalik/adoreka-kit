//! Modular Charts Page 3: Bar, Stacked, Horizontal, Diverging & Waterfall with full options.

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::snippets::chart_snippets;
use crate::docs_components::ChartReferenceSections;

/// All 5 bar variants: Grouped, Stacked, Horizontal, Diverging, and Waterfall.
#[component]
pub fn ChartsBarPage() -> Element {
    let mut mode = use_signal(|| "grouped");
    let mut renderer = use_signal(|| RendererMode::Auto);
    let log_scale = use_signal(|| false);
    let show_ref = use_signal(|| false);
    let h_metric = use_signal(|| "arr");
    let h_asc = use_signal(|| false);
    let neg_stack = use_signal(|| false);
    let scenario = use_signal(|| "actual");
    let subtotal_on = use_signal(|| true);
    let mut readout = use_signal(|| "Click any bar to inspect".to_owned());
    let mut styled = use_signal(|| true);

    let cur = *mode.read();
    let cur_renderer = *renderer.read();
    let use_log = *log_scale.read();
    let ref_on = *show_ref.read();
    let metric = *h_metric.read();
    let sort_asc = *h_asc.read();
    let with_neg = *neg_stack.read();
    let cur_scen = *scenario.read();
    let with_subtotal = *subtotal_on.read();
    let is_styled = *styled.read();
    let kind = match cur {
        "stacked" => ChartKind::StackedBar,
        "horizontal" => ChartKind::HorizontalBar,
        "diverging" => ChartKind::DivergingBar,
        "waterfall" => ChartKind::Waterfall,
        _ => ChartKind::Bar,
    };
    let (styled_code, headless_code) = chart_snippets(kind);

    let series = bar_series(kind, metric, sort_asc, with_neg, cur_scen, with_subtotal);
    let totals = if kind == ChartKind::Waterfall {
        if with_subtotal { vec![0, 3, 6] } else { vec![0, 5] }
    } else {
        Vec::new()
    };
    let y_scale = if use_log && kind == ChartKind::Bar {
        YScaleKind::Log { base: 10.0 }
    } else {
        YScaleKind::Linear
    };
    let reference_lines = if ref_on && kind == ChartKind::Bar {
        vec![ReferenceLine::new(350.0).with_label("Target $350k")]
    } else {
        Vec::new()
    };
    let reference_bands = if ref_on && kind == ChartKind::Bar {
        vec![ReferenceBand::new(200.0, 420.0).with_label("Healthy Band")]
    } else {
        Vec::new()
    };

    rsx! {
        section { id: "bar-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Cartesian (5 variants)",
                title: "Bar, Diverging & Waterfall",
                description: "Grouped (with Log10 scale & reference bands), stacked (with negative churn), horizontal leaderboards, diverging scenarios, and P&L waterfall bridges with subtotals.",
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
                    DemoControlGroup {
                        label: Some("Renderer"),
                        DemoControlButton { active: cur_renderer == RendererMode::Auto, on_click: move |()| renderer.set(RendererMode::Auto), label: "Auto" }
                        DemoControlButton { active: cur_renderer == RendererMode::Svg, on_click: move |()| renderer.set(RendererMode::Svg), label: "SVG" }
                        DemoControlButton { active: cur_renderer == RendererMode::Canvas, on_click: move |()| renderer.set(RendererMode::Canvas), label: "Canvas2D" }
                    }
                }),
                {render_bar_pills(kind, log_scale, show_ref, neg_stack, h_metric, h_asc, scenario, subtotal_on, use_log, ref_on, with_neg, metric, sort_asc, cur_scen, with_subtotal, &readout.read())}
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind,
                        renderer: cur_renderer,
                        y_scale,
                        reference_lines,
                        reference_bands,
                        series,
                        waterfall_totals: totals,
                        on_select: move |ev: ChartSelectEvent| {
                            readout.set(ev.label.map_or_else(
                                || "Selection cleared".to_owned(),
                                |lbl| format!("Selected: {lbl}"),
                            ));
                        },
                        chart::Header {
                            chart::Title { "{kind:?} Stage" }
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

// Helper renders variant-specific option pills for the Bar & Waterfall stage.
#[allow(clippy::too_many_arguments)]
fn render_bar_pills(
    kind: ChartKind,
    mut log_scale: Signal<bool>,
    mut show_ref: Signal<bool>,
    mut neg_stack: Signal<bool>,
    mut h_metric: Signal<&'static str>,
    mut h_asc: Signal<bool>,
    mut scenario: Signal<&'static str>,
    mut subtotal_on: Signal<bool>,
    use_log: bool,
    ref_on: bool,
    with_neg: bool,
    metric: &'static str,
    sort_asc: bool,
    cur_scen: &'static str,
    with_subtotal: bool,
    readout: &str,
) -> Element {
    rsx! {
        div { class: "ak-wm-pill-row", role: "group", "aria-label": "Bar variant options",
            if kind == ChartKind::Bar {
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if use_log { "true" } else { "false" }, onclick: move |_| log_scale.set(!use_log), "Log10 Scale" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if ref_on { "true" } else { "false" }, onclick: move |_| show_ref.set(!ref_on), "Reference Line + Band" }
            } else if kind == ChartKind::StackedBar {
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if with_neg { "true" } else { "false" }, onclick: move |_| neg_stack.set(!with_neg), "+ Refunds & Churn" }
            } else if kind == ChartKind::HorizontalBar {
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if metric == "arr" { "true" } else { "false" }, onclick: move |_| h_metric.set("arr"), "ARR" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if metric == "customers" { "true" } else { "false" }, onclick: move |_| h_metric.set("customers"), "Customers" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if metric == "orders" { "true" } else { "false" }, onclick: move |_| h_metric.set("orders"), "Orders" }
                button { r#type: "button", class: "ak-wm-pill", onclick: move |_| h_asc.set(!sort_asc), if sort_asc { "Sort: Low→High" } else { "Sort: High→Low" } }
            } else if kind == ChartKind::DivergingBar {
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_scen == "actual" { "true" } else { "false" }, onclick: move |_| scenario.set("actual"), "Actual" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_scen == "forecast" { "true" } else { "false" }, onclick: move |_| scenario.set("forecast"), "Forecast" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_scen == "stress" { "true" } else { "false" }, onclick: move |_| scenario.set("stress"), "Stress Test" }
            } else if kind == ChartKind::Waterfall {
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if with_subtotal { "true" } else { "false" }, onclick: move |_| subtotal_on.set(!with_subtotal), "Gross Profit Subtotal" }
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary); margin-inline-start: auto;", "{readout}" }
        }
    }
}

fn bar_series(
    kind: ChartKind,
    metric: &str,
    sort_asc: bool,
    with_neg: bool,
    scenario: &str,
    with_subtotal: bool,
) -> Vec<ChartSeries> {
    match kind {
        ChartKind::HorizontalBar => {
            let mut rows: Vec<(&str, f64)> = match metric {
                "customers" => vec![("KL", 480.0), ("SG", 610.0), ("Penang", 290.0), ("JB", 340.0)],
                "orders" => {
                    vec![("KL", 2140.0), ("SG", 2680.0), ("Penang", 1420.0), ("JB", 1790.0)]
                }
                _ => vec![("KL", 420.0), ("SG", 510.0), ("Penang", 290.0), ("JB", 340.0)],
            };
            rows.sort_by(|a, b| if sort_asc { a.1.total_cmp(&b.1) } else { b.1.total_cmp(&a.1) });
            vec![ChartSeries::new(
                metric.to_uppercase(),
                rows.into_iter().map(|(k, v)| DataPoint::new(k, v)).collect(),
            )]
        }
        ChartKind::DivergingBar => {
            let (exp, churn) = match scenario {
                "forecast" => ([112.0, 134.0, 148.0, 166.0], [-18.0, -16.0, -21.0, -19.0]),
                "stress" => ([54.0, 62.0, 48.0, 72.0], [-68.0, -74.0, -82.0, -59.0]),
                _ => ([84.0, 112.0, 96.0, 138.0], [-28.0, -19.0, -34.0, -22.0]),
            };
            vec![
                ChartSeries::new(
                    "Expansion",
                    ["Q1", "Q2", "Q3", "Q4"]
                        .iter()
                        .zip(exp)
                        .map(|(l, v)| DataPoint::new(*l, v))
                        .collect(),
                ),
                ChartSeries::new(
                    "Churn",
                    ["Q1", "Q2", "Q3", "Q4"]
                        .iter()
                        .zip(churn)
                        .map(|(l, v)| DataPoint::new(*l, v))
                        .collect(),
                ),
            ]
        }
        ChartKind::Waterfall => {
            let mut pts = vec![
                DataPoint::new("Start", 420.0),
                DataPoint::new("New ARR", 145.0),
                DataPoint::new("Expansion", 68.0),
            ];
            if with_subtotal {
                pts.push(DataPoint::new("Gross Profit", 633.0));
            }
            pts.push(DataPoint::new("Churn", -54.0));
            pts.push(DataPoint::new("Refunds", -21.0));
            pts.push(DataPoint::new("Ending", 558.0));
            vec![ChartSeries::new("Bridge", pts)]
        }
        ChartKind::StackedBar if with_neg => vec![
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
            ChartSeries::new(
                "Refunds & Churn",
                vec![
                    DataPoint::new("KL", -64.0),
                    DataPoint::new("SG", -42.0),
                    DataPoint::new("Penang", -58.0),
                    DataPoint::new("JB", -39.0),
                ],
            ),
        ],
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
