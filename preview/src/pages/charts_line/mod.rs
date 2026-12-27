//! Modular Charts Page 2: Line (Dual Y, NaN Gap, Brush), Scatter & 3-card Sparkline KPI strip.

mod data;

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use self::data::{SparklineStrip, line_series};
use crate::charts_data::snippets::chart_snippets;
use crate::docs_components::ChartReferenceSections;

/// Line, Scatter & Sparkline documentation page.
#[component]
pub fn ChartsLinePage() -> Element {
    let mode = use_signal(|| "line");
    let curve_kind = use_signal(|| CurveKind::Monotone);
    let renderer = use_signal(|| RendererMode::Auto);
    let gap_on = use_signal(|| false);
    let dual_axis = use_signal(|| false);
    let dots_on = use_signal(|| true);
    let target_on = use_signal(|| true);
    let titles_on = use_signal(|| true);
    let linear_x = use_signal(|| false);
    let indicator = use_signal(|| TooltipIndicator::Line);
    let tooltip_mode = use_signal(|| TooltipMode::Cursor);
    let timeframe = use_signal(|| "24h");
    let brush_range = use_signal(|| None::<(usize, usize)>);
    let readout = use_signal(|| "Click a point to inspect".to_owned());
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
                toolbar: Some(render_line_toolbar(
                    mode, curve_kind, renderer, brush_range, cur, cur_curve, cur_renderer, kind,
                )),
                {render_line_pills(
                    kind, is_composed, dual_axis, gap_on, target_on, titles_on, dots_on,
                    indicator, tooltip_mode, linear_x, timeframe, brush_range,
                    use_dual, inject_gap, show_target, show_titles, show_dots,
                    cur_ind, cur_tmode, use_linear_x, tf, &readout.read(),
                )}
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    if kind == ChartKind::Sparkline {
                        SparklineStrip { tf, cur_curve, show_dots }
                    } else {
                        LineStageChart {
                            kind, cur_curve, cur_renderer, use_linear_x, show_dots, cur_ind,
                            cur_tmode, brush_range, use_dual, is_composed, show_titles,
                            series, ref_lines, ref_bands, readout,
                        }
                    }
                }
            }
        }

        ChartReferenceSections {}
    }
}

// Toolbar helper groups interactive control signals for Line, Scatter, and Sparkline.
#[allow(clippy::too_many_arguments)]
fn render_line_toolbar(
    mut mode: Signal<&'static str>,
    mut curve_kind: Signal<CurveKind>,
    mut renderer: Signal<RendererMode>,
    mut brush_range: Signal<Option<(usize, usize)>>,
    cur: &'static str,
    cur_curve: CurveKind,
    cur_renderer: RendererMode,
    kind: ChartKind,
) -> Element {
    rsx! {
        DemoControlGroup { label: Some("Kind"),
            DemoControlButton { active: cur == "line", on_click: move |()| { mode.set("line"); brush_range.set(None); }, label: "Line" }
            DemoControlButton { active: cur == "composed", on_click: move |()| { mode.set("composed"); brush_range.set(None); }, label: "Composed (Bar+Line)" }
            DemoControlButton { active: cur == "scatter", on_click: move |()| { mode.set("scatter"); brush_range.set(None); }, label: "Scatter" }
            DemoControlButton { active: cur == "sparkline", on_click: move |()| mode.set("sparkline"), label: "Sparkline (3)" }
        }
        DemoControlGroup { label: Some("Curve"),
            DemoControlButton { active: cur_curve == CurveKind::Monotone, on_click: move |()| curve_kind.set(CurveKind::Monotone), label: "Monotone" }
            DemoControlButton { active: cur_curve == CurveKind::Linear, on_click: move |()| curve_kind.set(CurveKind::Linear), label: "Linear" }
            DemoControlButton { active: cur_curve == CurveKind::Step, on_click: move |()| curve_kind.set(CurveKind::Step), label: "Step" }
        }
        if kind != ChartKind::Sparkline {
            DemoControlGroup { label: Some("Renderer"),
                DemoControlButton { active: cur_renderer == RendererMode::Auto, on_click: move |()| renderer.set(RendererMode::Auto), label: "Auto" }
                DemoControlButton { active: cur_renderer == RendererMode::Svg, on_click: move |()| renderer.set(RendererMode::Svg), label: "SVG" }
                DemoControlButton { active: cur_renderer == RendererMode::Canvas, on_click: move |()| renderer.set(RendererMode::Canvas), label: "Canvas2D" }
            }
        }
    }
}

// Pill-bar helper groups variant-specific options cleanly.
#[allow(clippy::too_many_arguments)]
fn render_line_pills(
    kind: ChartKind,
    is_composed: bool,
    mut dual_axis: Signal<bool>,
    mut gap_on: Signal<bool>,
    mut target_on: Signal<bool>,
    mut titles_on: Signal<bool>,
    mut dots_on: Signal<bool>,
    mut indicator: Signal<TooltipIndicator>,
    mut tooltip_mode: Signal<TooltipMode>,
    mut linear_x: Signal<bool>,
    mut timeframe: Signal<&'static str>,
    mut brush_range: Signal<Option<(usize, usize)>>,
    use_dual: bool,
    inject_gap: bool,
    show_target: bool,
    show_titles: bool,
    show_dots: bool,
    cur_ind: TooltipIndicator,
    cur_tmode: TooltipMode,
    use_linear_x: bool,
    tf: &'static str,
    readout: &str,
) -> Element {
    rsx! {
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
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary); margin-inline-start: auto;", "{readout}" }
        }
    }
}

#[component]
fn LineStageChart(
    kind: ChartKind,
    cur_curve: CurveKind,
    cur_renderer: RendererMode,
    use_linear_x: bool,
    show_dots: bool,
    cur_ind: TooltipIndicator,
    cur_tmode: TooltipMode,
    brush_range: Signal<Option<(usize, usize)>>,
    use_dual: bool,
    is_composed: bool,
    show_titles: bool,
    series: Vec<ChartSeries>,
    ref_lines: Vec<ReferenceLine>,
    ref_bands: Vec<ReferenceBand>,
    mut readout: Signal<String>,
) -> Element {
    rsx! {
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
            y2_formatter: (use_dual || is_composed).then(|| ValueFormatter::new(|v| format!("{v:.0}%"))),
            x_axis_title: (show_titles && kind == ChartKind::Line).then(|| if is_composed { "Quarter".to_string() } else { "Month".to_string() }),
            y_axis_title: (show_titles && kind == ChartKind::Line).then(|| if is_composed { "Revenue ($k)".to_string() } else { "GMV ($k)".to_string() }),
            y2_axis_title: (show_titles && kind == ChartKind::Line && (use_dual || is_composed)).then(|| if is_composed { "Margin (%)".to_string() } else { "Conversion (%)".to_string() }),
            series,
            reference_lines: if is_composed { Vec::new() } else { ref_lines },
            reference_bands: if is_composed { Vec::new() } else { ref_bands },
            on_select: move |ev: ChartSelectEvent| {
                readout.set(ev.label.map_or_else(|| "Selection cleared".to_owned(), |lbl| format!("Selected: {lbl}")));
            },
            chart::Header {
                chart::Title {
                    if is_composed { "Composed Revenue, Margin & Milestones" }
                    else if kind == ChartKind::Scatter { "API Latency Distribution (ms)" }
                    else { "GMV Telemetry & Dual Y-Axis" }
                }
                chart::Legend {}
            }
            chart::Canvas {}
            chart::Tooltip {}
        }
    }
}
