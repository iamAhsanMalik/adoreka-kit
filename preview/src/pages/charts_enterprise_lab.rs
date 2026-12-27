//! Scales, Dual Axis, Brush Zoom & SVG/CSV Export Lab (1 live chart mounted at a time).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const LAB_CODE: &str = r#"use adoreka_kit::prelude::*;

rsx! {
    chart::Root {
        kind: ChartKind::Bar,
        y_scale: YScaleKind::Log { base: 10.0 },
        reference_lines: vec![ReferenceLine::new(1000.0).with_label("SLO 1k")],
        reference_bands: vec![ReferenceBand::new(500.0, 2500.0).with_label("Target Band")],
        brush_enabled: true,
        series,
        chart::Header { chart::Title { "Scales & Export Lab" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;

/// Interactive Scales, Dual Axis, Brush Zoom & Export Lab page.
#[component]
pub fn ChartsEnterpriseLabPage() -> Element {
    let mut tab = use_signal(|| "log");
    let mut brush = use_signal(|| None::<(usize, usize)>);
    let mut empty_mode = use_signal(|| false);
    let mut clip_fixed = use_signal(|| true);
    let mut x_ref_on = use_signal(|| true);
    let mut styled = use_signal(|| true);
    let mut selected = use_signal(|| "Click a bucket to highlight".to_owned());

    let active = *tab.read();
    let is_empty = *empty_mode.read();
    let fixed_on = *clip_fixed.read();
    let show_x_ref = *x_ref_on.read();
    let is_styled = *styled.read();

    let (kind, series, y_scale, x_scale, y_domain, ref_lines, ref_bands, y2_fmt) =
        lab_scenario(active, is_empty, fixed_on, show_x_ref);

    let mut cfg = SceneConfig::default();
    cfg.kind = kind;
    cfg.y_scale = y_scale;
    cfg.x_scale = x_scale;
    cfg.y_domain = y_domain;
    let empty_hidden = std::collections::BTreeSet::new();
    let scene =
        adoreka_kit::charts::core::scene::build_chart_scene(&series, &[], &empty_hidden, &cfg);
    let svg_preview = to_svg_string_with_prefix(&scene, "lab-export");
    let csv_preview = build_csv(&series);

    rsx! {
        section { id: "lab-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Interactive Lab",
                title: "Scales, Dual Axis, Brush & Export",
                description: "Hands-on verification for Log10 scales, ReferenceBands, dual Y-axes, drag-to-zoom brush, unsorted ISO-8601 Time scales, fixed-domain clipping, NaN/empty resilience, and pure-Rust SVG/CSV export.",
            }
        }
        section { id: "lab-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Scales & Export Stage",
                code: LAB_CODE,
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Experiment"),
                        DemoControlButton { active: active == "log", on_click: move |()| { tab.set("log"); brush.set(None); }, label: "Log10 + Band" }
                        DemoControlButton { active: active == "dual", on_click: move |()| { tab.set("dual"); brush.set(None); }, label: "Dual Y + Brush" }
                        DemoControlButton { active: active == "resilience", on_click: move |()| { tab.set("resilience"); brush.set(None); }, label: "Time + Clip + Empty" }
                    }
                }),
                div { class: "ak-wm-pill-row",
                    if active == "resilience" {
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if fixed_on { "true" } else { "false" }, onclick: move |_| clip_fixed.set(!fixed_on), "Fixed Domain (100–280)" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if show_x_ref { "true" } else { "false" }, onclick: move |_| x_ref_on.set(!show_x_ref), "Vertical X-Ref" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if is_empty { "true" } else { "false" }, onclick: move |_| empty_mode.set(!is_empty), "Empty Dataset State" }
                    }
                    if brush.read().is_some() {
                        button { r#type: "button", class: "ak-wm-pill", onclick: move |_| brush.set(None), "Reset Brush" }
                    }
                    span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary); margin-inline-start: auto;", "{selected.read()}" }
                }
                div { class: if is_styled { "adoreka-styled" } else { "" }, style: "width: 100%;",
                    chart::Root {
                        kind, y_scale, x_scale, y_domain, series, reference_lines: ref_lines,
                        reference_bands: ref_bands, brush_enabled: active == "dual",
                        brush_range: Some(brush),
                        y_formatter: Some(ValueFormatter::new(format_compact_number)),
                        y2_formatter: y2_fmt,
                        x_axis_title: (active == "dual").then(|| "Month".to_string()),
                        y_axis_title: (active == "dual").then(|| "Revenue ($k)".to_string()),
                        y2_axis_title: (active == "dual").then(|| "Margin (%)".to_string()),
                        on_select: move |ev: ChartSelectEvent| {
                            selected.set(ev.label.map_or_else(|| "Cleared".to_owned(), |l| format!("Selected: {l}")));
                        },
                        chart::Header { chart::Title { "Scales & Export Lab" } chart::Legend {} }
                        chart::Canvas {}
                        if active == "dual" { chart::BrushSlider {} }
                        if active == "resilience" { chart::Empty {} }
                        chart::Tooltip {}
                    }
                }
            }
        }
        section { id: "lab-export", class: "dx-doc-section",
            h2 { class: "dx-h2", "Pure-Rust SVG & RFC-4180 CSV Output" }
            div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 0.75rem;",
                div {
                    h3 { class: "dx-h3", "SVG Output ({svg_preview.len()} bytes)" }
                    pre { tabindex: "0", style: "max-height: 12rem; overflow: auto; padding: 0.75rem; border: 1px solid var(--kit-border); border-radius: 8px; background: var(--kit-surface); font-family: var(--kit-font-mono); font-size: 0.6875rem;", "{svg_preview}" }
                }
                div {
                    h3 { class: "dx-h3", "CSV Output ({csv_preview.len()} bytes)" }
                    pre { tabindex: "0", style: "max-height: 12rem; overflow: auto; padding: 0.75rem; border: 1px solid var(--kit-border); border-radius: 8px; background: var(--kit-surface); font-family: var(--kit-font-mono); font-size: 0.6875rem;", "{csv_preview}" }
                }
            }
        }
    }
}

// Tuple groups the scenario configuration for the interactive lab stage.
#[allow(clippy::type_complexity)]
fn lab_scenario(
    active: &str,
    is_empty: bool,
    fixed_on: bool,
    show_x_ref: bool,
) -> (
    ChartKind,
    Vec<ChartSeries>,
    YScaleKind,
    XScaleKind,
    ScaleDomain,
    Vec<ReferenceLine>,
    Vec<ReferenceBand>,
    Option<ValueFormatter>,
) {
    match active {
        "dual" => (
            ChartKind::Line,
            vec![
                ChartSeries::new(
                    "Revenue ($k)",
                    vec![
                        DataPoint::new("Jan", 120.0),
                        DataPoint::new("Feb", 165.0),
                        DataPoint::new("Mar", 190.0),
                        DataPoint::new("Apr", 240.0),
                        DataPoint::new("May", 285.0),
                        DataPoint::new("Jun", 318.0),
                    ],
                ),
                ChartSeries::new(
                    "Margin %",
                    vec![
                        DataPoint::new("Jan", 18.0),
                        DataPoint::new("Feb", 22.0),
                        DataPoint::new("Mar", 24.0),
                        DataPoint::new("Apr", 29.0),
                        DataPoint::new("May", 33.0),
                        DataPoint::new("Jun", 36.0),
                    ],
                )
                .with_y_axis(YAxisSide::Right),
            ],
            YScaleKind::Linear,
            XScaleKind::Category,
            ScaleDomain::default(),
            Vec::new(),
            Vec::new(),
            Some(ValueFormatter::new(|v| format!("{v:.0}%"))),
        ),
        "resilience" => (
            ChartKind::Area,
            if is_empty {
                Vec::new()
            } else {
                vec![ChartSeries::new(
                    "Throughput",
                    vec![
                        DataPoint::new("2026-04-01", 210.0),
                        DataPoint::new("2026-01-01", 118.0),
                        DataPoint::new("2026-05-01", f64::NAN),
                        DataPoint::new("2026-02-01", 164.0),
                        DataPoint::new("2026-06-01", 296.0),
                        DataPoint::new("2026-03-01", 192.0),
                    ],
                )]
            },
            YScaleKind::Linear,
            XScaleKind::Time,
            if fixed_on { ScaleDomain::fixed(100.0, 280.0) } else { ScaleDomain::default() },
            if show_x_ref {
                parse_timestamp_ms("2026-03-15")
                    .map(|ts| vec![ReferenceLine::new(ts).on_x_axis().with_label("Release")])
                    .unwrap_or_default()
            } else {
                Vec::new()
            },
            if show_x_ref {
                match (parse_timestamp_ms("2026-04-01"), parse_timestamp_ms("2026-05-01")) {
                    (Some(from), Some(to)) => {
                        vec![ReferenceBand::new(from, to).on_x_axis().with_label("Freeze")]
                    }
                    _ => Vec::new(),
                }
            } else {
                Vec::new()
            },
            None,
        ),
        _ => (
            ChartKind::Bar,
            vec![ChartSeries::new(
                "Requests",
                vec![
                    DataPoint::new("Auth", 180.0),
                    DataPoint::new("Billing", 840.0),
                    DataPoint::new("Search", 4_200.0),
                    DataPoint::new("CDN", 28_500.0),
                    DataPoint::new("Ingest", 115_000.0),
                ],
            )],
            YScaleKind::Log { base: 10.0 },
            XScaleKind::Category,
            ScaleDomain::default(),
            vec![ReferenceLine::new(1_000.0).with_label("SLO 1k")],
            vec![ReferenceBand::new(500.0, 5_000.0).with_label("Target Corridor")],
            None,
        ),
    }
}

fn build_csv(series: &[ChartSeries]) -> String {
    let mut out = String::from("label");
    for s in series {
        out.push(',');
        out.push_str(&s.name);
    }
    out.push('\n');
    let rows = series.first().map_or(0, |s| s.points.len());
    for i in 0..rows {
        let lbl = series.first().and_then(|s| s.points.get(i)).map_or("", |p| p.label.as_str());
        out.push_str(lbl);
        for s in series {
            out.push(',');
            if let Some(p) = s.points.get(i)
                && p.value.is_finite()
            {
                let _ = std::fmt::Write::write_fmt(&mut out, format_args!("{:.2}", p.value));
            }
        }
        out.push('\n');
    }
    out
}
