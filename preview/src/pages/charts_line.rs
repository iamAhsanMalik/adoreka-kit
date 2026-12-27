//! Modular Charts Page 2: Line (Dual Y, NaN Gap, Brush), Scatter & 3-card Sparkline KPI strip.

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::snippets::chart_snippets;
use crate::docs_components::ChartReferenceSections;

/// Line, Scatter & Sparkline documentation page.
#[component]
pub fn ChartsLinePage() -> Element {
    let mut mode = use_signal(|| "line");
    let mut curve_kind = use_signal(|| CurveKind::Monotone);
    let mut renderer = use_signal(|| RendererMode::Auto);
    let mut gap_on = use_signal(|| false);
    let mut dual_axis = use_signal(|| false);
    let mut dots_on = use_signal(|| true);
    let mut target_on = use_signal(|| true);
    let mut titles_on = use_signal(|| true);
    let mut linear_x = use_signal(|| false);
    let mut indicator = use_signal(|| TooltipIndicator::Line);
    let mut tooltip_mode = use_signal(|| TooltipMode::Cursor);
    let mut timeframe = use_signal(|| "24h");
    let mut brush_range = use_signal(|| None::<(usize, usize)>);
    let mut readout = use_signal(|| "Click a point to inspect".to_owned());
    let mut styled = use_signal(|| true);

    let cur = *mode.read();
    let cur_curve = *curve_kind.read();
    let cur_renderer = *renderer.read();
    let inject_gap = *gap_on.read();
    let use_dual = *dual_axis.read();
    let show_dots = *dots_on.read();
    let show_target = *target_on.read();
    let show_titles = *titles_on.read();
    let use_linear_x = *linear_x.read();
    let is_composed = cur == "composed";
    let cur_ind = *indicator.read();
    let cur_tmode = *tooltip_mode.read();
    let tf = *timeframe.read();
    let is_styled = *styled.read();
    let kind = match cur {
        "scatter" => ChartKind::Scatter,
        "sparkline" => ChartKind::Sparkline,
        _ => ChartKind::Line,
    };
    let (styled_code, headless_code) = chart_snippets(kind);

    let series = line_series(kind, is_composed, inject_gap, use_dual, use_linear_x);
    let ref_lines = if show_target && kind == ChartKind::Line {
        vec![ReferenceLine::new(200.0).with_label("SLA Target $200k")]
    } else if show_target && kind == ChartKind::Scatter {
        vec![ReferenceLine::new(100.0).with_label("Latency Budget 100ms")]
    } else {
        Vec::new()
    };
    let ref_bands = if show_target && kind == ChartKind::Scatter {
        vec![ReferenceBand::new(20.0, 75.0).with_label("Target ROI Zone")]
    } else {
        Vec::new()
    };

    rsx! {
        section { id: "line-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Cartesian (3 variants)",
                title: "Line, Scatter & Sparkline",
                description: "Dual Y-axes, curve modes (Monotone/Linear/Step), NaN outage gaps, dots, reference lines & bands, TooltipIndicator/Mode, brush zoom, continuous X scatter, and a 3-card inline KPI Sparkline strip.",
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
                        DemoControlButton { active: cur == "line", on_click: move |()| { mode.set("line"); brush_range.set(None); }, label: "Line" }
                        DemoControlButton { active: cur == "composed", on_click: move |()| { mode.set("composed"); brush_range.set(None); }, label: "Composed (Bar+Line)" }
                        DemoControlButton { active: cur == "scatter", on_click: move |()| { mode.set("scatter"); brush_range.set(None); }, label: "Scatter" }
                        DemoControlButton { active: cur == "sparkline", on_click: move |()| mode.set("sparkline"), label: "Sparkline (3)" }
                    }
                    DemoControlGroup {
                        label: Some("Curve"),
                        DemoControlButton { active: cur_curve == CurveKind::Monotone, on_click: move |()| curve_kind.set(CurveKind::Monotone), label: "Monotone" }
                        DemoControlButton { active: cur_curve == CurveKind::Linear, on_click: move |()| curve_kind.set(CurveKind::Linear), label: "Linear" }
                        DemoControlButton { active: cur_curve == CurveKind::Step, on_click: move |()| curve_kind.set(CurveKind::Step), label: "Step" }
                    }
                    if kind != ChartKind::Sparkline {
                        DemoControlGroup {
                            label: Some("Renderer"),
                            DemoControlButton { active: cur_renderer == RendererMode::Auto, on_click: move |()| renderer.set(RendererMode::Auto), label: "Auto" }
                            DemoControlButton { active: cur_renderer == RendererMode::Svg, on_click: move |()| renderer.set(RendererMode::Svg), label: "SVG" }
                            DemoControlButton { active: cur_renderer == RendererMode::Canvas, on_click: move |()| renderer.set(RendererMode::Canvas), label: "Canvas2D" }
                        }
                    }
                }),
                div { class: "ak-wm-pill-row", role: "group", "aria-label": "Line options",
                    if kind == ChartKind::Line {
                        if !is_composed {
                            button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if use_dual { "true" } else { "false" }, onclick: move |_| dual_axis.set(!use_dual), "Dual Y-Axis" }
                            button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if inject_gap { "true" } else { "false" }, onclick: move |_| gap_on.set(!inject_gap), "NaN Gap" }
                            button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if show_target { "true" } else { "false" }, onclick: move |_| target_on.set(!show_target), "SLA Line" }
                        }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if show_titles { "true" } else { "false" }, onclick: move |_| titles_on.set(!show_titles), "Axis Titles" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if show_dots { "true" } else { "false" }, onclick: move |_| dots_on.set(!show_dots), "Dots" }
                        button { r#type: "button", class: "ak-wm-pill", onclick: move |_| indicator.set(match cur_ind { TooltipIndicator::Dot => TooltipIndicator::Line, TooltipIndicator::Line => TooltipIndicator::Dashed, _ => TooltipIndicator::Dot }), "Indicator: {cur_ind.as_str()}" }
                        button { r#type: "button", class: "ak-wm-pill", onclick: move |_| tooltip_mode.set(match cur_tmode { TooltipMode::Cursor => TooltipMode::Pinned, TooltipMode::Pinned => TooltipMode::Inline, _ => TooltipMode::Cursor }), "Tooltip: {cur_tmode:?}" }
                    } else if kind == ChartKind::Scatter {
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if use_linear_x { "true" } else { "false" }, onclick: move |_| linear_x.set(!use_linear_x), "Linear X-Axis" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if show_target { "true" } else { "false" }, onclick: move |_| target_on.set(!show_target), "ROI Band" }
                    } else {
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if tf == "1h" { "true" } else { "false" }, onclick: move |_| timeframe.set("1h"), "1H" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if tf == "24h" { "true" } else { "false" }, onclick: move |_| timeframe.set("24h"), "24H" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if tf == "7d" { "true" } else { "false" }, onclick: move |_| timeframe.set("7d"), "7D" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if show_dots { "true" } else { "false" }, onclick: move |_| dots_on.set(!show_dots), "Dots" }
                    }
                    if brush_range.read().is_some() {
                        button { r#type: "button", class: "ak-wm-pill", onclick: move |_| brush_range.set(None), "Reset Zoom" }
                    }
                    span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary); margin-inline-start: auto;", "{readout.read()}" }
                }
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    if kind == ChartKind::Sparkline {
                        SparklineStrip { tf, cur_curve, show_dots }
                    } else {
                        chart::Root {
                            kind,
                            curve: cur_curve,
                            renderer: cur_renderer,
                            x_scale: if use_linear_x && kind == ChartKind::Scatter { XScaleKind::Linear } else { XScaleKind::Category },
                            show_dots,
                            tooltip_indicator: cur_ind,
                            tooltip_mode: cur_tmode,
                            brush_enabled: kind == ChartKind::Line,
                            brush_range: Some(brush_range),
                            y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
                            y2_formatter: if use_dual || is_composed { Some(ValueFormatter::new(|v| format!("{v:.0}%"))) } else { None },
                            x_axis_title: (show_titles && kind == ChartKind::Line).then(|| if is_composed { "Quarter".to_string() } else { "Month".to_string() }),
                            y_axis_title: (show_titles && kind == ChartKind::Line).then(|| if is_composed { "Revenue ($k)".to_string() } else { "GMV ($k)".to_string() }),
                            y2_axis_title: (show_titles && kind == ChartKind::Line && (use_dual || is_composed)).then(|| if is_composed { "Margin (%)".to_string() } else { "Conversion (%)".to_string() }),
                            series,
                            reference_lines: if is_composed { Vec::new() } else { ref_lines },
                            reference_bands: if is_composed { Vec::new() } else { ref_bands },
                            on_select: move |ev: ChartSelectEvent| {
                                readout.set(ev.label.map_or_else(
                                    || "Selection cleared".to_owned(),
                                    |lbl| format!("Selected: {lbl}"),
                                ));
                            },
                            chart::Header {
                                chart::Title {
                                    if is_composed {
                                        "Composed Revenue, Margin & Milestones"
                                    } else if kind == ChartKind::Scatter {
                                        "API Latency Distribution (ms)"
                                    } else {
                                        "GMV Telemetry & Dual Y-Axis"
                                    }
                                }
                                chart::Legend {}
                            }
                            chart::Canvas {}
                            chart::Tooltip {}
                        }
                    }
                }
            }
        }

        ChartReferenceSections {}
    }
}

#[component]
fn SparklineStrip(tf: &'static str, cur_curve: CurveKind, show_dots: bool) -> Element {
    let cards = match tf {
        "1h" => [
            ("Requests / sec", "14.2k", vec![11.0, 12.4, 13.8, 12.9, 14.5, 14.2]),
            ("Error Rate", "0.18%", vec![0.42, 0.31, 0.25, 0.29, 0.20, 0.18]),
            ("Edge p95", "41 ms", vec![52.0, 49.0, 46.0, 44.0, 43.0, 41.0]),
        ],
        "7d" => [
            ("Requests / sec", "11.8k", vec![8.2, 9.5, 10.1, 11.4, 10.9, 11.8]),
            ("Error Rate", "0.24%", vec![0.38, 0.33, 0.29, 0.22, 0.26, 0.24]),
            ("Edge p95", "46 ms", vec![61.0, 58.0, 54.0, 49.0, 48.0, 46.0]),
        ],
        _ => [
            ("Requests / sec", "12.9k", vec![9.8, 10.6, 11.9, 13.1, 12.4, 12.9]),
            ("Error Rate", "0.21%", vec![0.35, 0.28, 0.24, 0.27, 0.22, 0.21]),
            ("Edge p95", "43 ms", vec![55.0, 52.0, 48.0, 45.0, 44.0, 43.0]),
        ],
    };
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 0.75rem;",
            for (label, kpi, vals) in cards {
                div {
                    key: "{label}",
                    style: "padding: 0.875rem; border: 1px solid var(--kit-border); border-radius: 8px; background: var(--kit-surface);",
                    div { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "{label} ({tf})" }
                    div { style: "font-size: 1.25rem; font-weight: 700; margin-bottom: 0.375rem;", "{kpi}" }
                    chart::Root {
                        kind: ChartKind::Sparkline,
                        curve: cur_curve,
                        show_dots,
                        show_grid: false,
                        show_axes: false,
                        tooltip_mode: TooltipMode::Inline,
                        height: 72.0,
                        series: vec![ChartSeries::new(
                            label,
                            vals.into_iter().enumerate().map(|(i, v)| DataPoint::new(format!("T{i}"), v)).collect(),
                        )],
                        chart::Canvas {}
                        chart::Tooltip {}
                    }
                }
            }
        }
    }
}

fn line_series(
    kind: ChartKind,
    is_composed: bool,
    inject_gap: bool,
    use_dual: bool,
    linear_x: bool,
) -> Vec<ChartSeries> {
    if is_composed {
        return vec![
            ChartSeries::new(
                "Revenue ($k)",
                vec![
                    DataPoint::new("Q1", 120.0),
                    DataPoint::new("Q2", 168.0),
                    DataPoint::new("Q3", 152.0),
                    DataPoint::new("Q4", 214.0),
                ],
            )
            .with_kind(SeriesKind::Bar),
            ChartSeries::new(
                "Margin %",
                vec![
                    DataPoint::new("Q1", 21.0),
                    DataPoint::new("Q2", 26.0),
                    DataPoint::new("Q3", 24.0),
                    DataPoint::new("Q4", 31.0),
                ],
            )
            .with_kind(SeriesKind::Line)
            .with_y_axis(YAxisSide::Right),
            ChartSeries::new(
                "Milestones",
                vec![
                    DataPoint::new("Q1", 105.0),
                    DataPoint::new("Q2", 148.0),
                    DataPoint::new("Q3", 136.0),
                    DataPoint::new("Q4", 198.0),
                ],
            )
            .with_kind(SeriesKind::Scatter),
        ];
    }
    if kind == ChartKind::Scatter {
        let xs = if linear_x {
            ["10", "25", "40", "55", "72", "90"]
        } else {
            ["S1", "S2", "S3", "S4", "S5", "S6"]
        };
        return vec![
            ChartSeries::new(
                "Edge p95",
                xs.iter()
                    .zip([28.0, 42.0, 35.0, 68.0, 51.0, 74.0])
                    .map(|(x, y)| DataPoint::new(*x, y))
                    .collect(),
            ),
            ChartSeries::new(
                "Origin p95",
                xs.iter()
                    .zip([92.0, 118.0, 104.0, 146.0, 129.0, 158.0])
                    .map(|(x, y)| DataPoint::new(*x, y))
                    .collect(),
            ),
        ];
    }
    let mut out = vec![ChartSeries::new(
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
    )];
    if use_dual {
        out.push(
            ChartSeries::new(
                "Conversion %",
                vec![
                    DataPoint::new("Jan", 24.0),
                    DataPoint::new("Feb", 28.0),
                    DataPoint::new("Mar", 31.0),
                    DataPoint::new("Apr", 29.0),
                    DataPoint::new("May", 36.0),
                    DataPoint::new("Jun", 41.0),
                    DataPoint::new("Jul", 44.0),
                ],
            )
            .with_y_axis(YAxisSide::Right),
        );
    }
    out
}
