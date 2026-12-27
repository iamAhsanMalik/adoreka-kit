//! Modular Charts Page 1: Area, Stacked Area & 100% Expanded with full interactive controls.

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::snippets::chart_snippets;
use crate::docs_components::ChartReferenceSections;

/// Area, Stacked Area & 100% Expanded documentation page.
#[component]
pub fn ChartsAreaPage() -> Element {
    let mode = use_signal(|| "stacked");
    let curve_kind = use_signal(|| CurveKind::Monotone);
    let renderer = use_signal(|| RendererMode::Auto);
    let mut time_axis = use_signal(|| false);
    let mut fixed_domain = use_signal(|| false);
    let mut show_band = use_signal(|| false);
    let mut show_total = use_signal(|| true);
    let mut brush_range = use_signal(|| None::<(usize, usize)>);
    let mut selected_readout = use_signal(|| "Click any bucket to inspect".to_owned());
    let mut styled = use_signal(|| true);

    let cur = *mode.read();
    let cur_curve = *curve_kind.read();
    let cur_renderer = *renderer.read();
    let use_time = *time_axis.read();
    let use_fixed = *fixed_domain.read();
    let band_on = *show_band.read();
    let total_on = *show_total.read();
    let has_brush = brush_range.read().is_some();
    let is_styled = *styled.read();
    let kind = match cur {
        "area" => ChartKind::Area,
        "expanded" => ChartKind::StackedAreaExpanded,
        _ => ChartKind::StackedArea,
    };
    let (styled_code, headless_code) = chart_snippets(kind);

    let series = area_series(kind, use_time);
    let formatter = if kind == ChartKind::StackedAreaExpanded {
        ValueFormatter::new(|v| format!("{v:.0}%"))
    } else {
        ValueFormatter::new(|v| format!("${v:.0}k"))
    };
    let y_domain = if use_fixed && kind == ChartKind::Area {
        ScaleDomain::fixed(0.0, 220.0)
    } else {
        ScaleDomain::default()
    };
    let reference_bands = if band_on && kind != ChartKind::StackedAreaExpanded {
        vec![ReferenceBand::new(110.0, 210.0).with_label("Target Corridor")]
    } else {
        Vec::new()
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
                description: "Monotone, linear, or step area charts with Time X-axis auto-sorting, fixed domain clipping, reference corridors, drag brush zoom, adaptive SVG/Canvas rendering, and tooltip totals.",
            }
        }

        section { id: "area-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Area Chart Stage",
                code: styled_code,
                headless_code: Some(headless_code),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(render_area_toolbar(mode, curve_kind, renderer, brush_range, cur, cur_curve, cur_renderer)),
                div { class: "ak-wm-pill-row", role: "group", "aria-label": "Area capabilities",
                    if kind == ChartKind::Area {
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if use_time { "true" } else { "false" }, onclick: move |_| time_axis.set(!use_time), "Time X-Axis" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if use_fixed { "true" } else { "false" }, onclick: move |_| fixed_domain.set(!use_fixed), "Fixed Domain (0–220)" }
                    }
                    if kind != ChartKind::StackedAreaExpanded {
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if band_on { "true" } else { "false" }, onclick: move |_| show_band.set(!band_on), "ReferenceBand" }
                    }
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if total_on { "true" } else { "false" }, onclick: move |_| show_total.set(!total_on), "Tooltip Total" }
                    if has_brush {
                        button { r#type: "button", class: "ak-wm-pill", onclick: move |_| brush_range.set(None), "Reset Zoom" }
                    }
                    span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary); margin-inline-start: auto;", "{selected_readout.read()}" }
                }
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind,
                        curve: cur_curve,
                        renderer: cur_renderer,
                        x_scale: if use_time && kind == ChartKind::Area { XScaleKind::Time } else { XScaleKind::Category },
                        y_domain,
                        series,
                        reference_bands,
                        brush_enabled: true,
                        brush_range: Some(brush_range),
                        show_tooltip_total: total_on,
                        y_formatter: Some(formatter),
                        on_select: move |ev: ChartSelectEvent| {
                            selected_readout.set(ev.label.map_or_else(
                                || "Selection cleared".to_owned(),
                                |lbl| format!("Selected bucket: {lbl}"),
                            ));
                        },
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

fn render_area_toolbar(
    mut mode: Signal<&'static str>,
    mut curve_kind: Signal<CurveKind>,
    mut renderer: Signal<RendererMode>,
    mut brush_range: Signal<Option<(usize, usize)>>,
    cur: &'static str,
    cur_curve: CurveKind,
    cur_renderer: RendererMode,
) -> Element {
    rsx! {
        DemoControlGroup { label: Some("Variant"),
            DemoControlButton { active: cur == "stacked", on_click: move |()| { mode.set("stacked"); brush_range.set(None); }, label: "Stacked" }
            DemoControlButton { active: cur == "area", on_click: move |()| { mode.set("area"); brush_range.set(None); }, label: "Overlaid" }
            DemoControlButton { active: cur == "expanded", on_click: move |()| { mode.set("expanded"); brush_range.set(None); }, label: "100% Mix" }
        }
        DemoControlGroup { label: Some("Curve"),
            DemoControlButton { active: cur_curve == CurveKind::Monotone, on_click: move |()| curve_kind.set(CurveKind::Monotone), label: "Monotone" }
            DemoControlButton { active: cur_curve == CurveKind::Linear, on_click: move |()| curve_kind.set(CurveKind::Linear), label: "Linear" }
            DemoControlButton { active: cur_curve == CurveKind::Step, on_click: move |()| curve_kind.set(CurveKind::Step), label: "Step" }
        }
        DemoControlGroup { label: Some("Renderer"),
            DemoControlButton { active: cur_renderer == RendererMode::Auto, on_click: move |()| renderer.set(RendererMode::Auto), label: "Auto" }
            DemoControlButton { active: cur_renderer == RendererMode::Svg, on_click: move |()| renderer.set(RendererMode::Svg), label: "SVG" }
            DemoControlButton { active: cur_renderer == RendererMode::Canvas, on_click: move |()| renderer.set(RendererMode::Canvas), label: "Canvas2D" }
        }
    }
}

fn area_series(kind: ChartKind, use_time: bool) -> Vec<ChartSeries> {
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

    if use_time && kind == ChartKind::Area {
        // Deliberately unsorted ISO-8601 dates to prove XScaleKind::Time auto-sorts chronologically.
        return vec![
            ChartSeries::new(
                "Cash Flow",
                vec![
                    DataPoint::new("2026-04-01", 195.0),
                    DataPoint::new("2026-01-01", 110.0),
                    DataPoint::new("2026-06-01", 268.0),
                    DataPoint::new("2026-02-01", 138.0),
                    DataPoint::new("2026-05-01", 224.0),
                    DataPoint::new("2026-03-01", 162.0),
                ],
            ),
            ChartSeries::new(
                "Cloud Spend",
                vec![
                    DataPoint::new("2026-04-01", 128.0),
                    DataPoint::new("2026-01-01", 65.0),
                    DataPoint::new("2026-06-01", 192.0),
                    DataPoint::new("2026-02-01", 82.0),
                    DataPoint::new("2026-05-01", 156.0),
                    DataPoint::new("2026-03-01", 94.0),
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
