//! Adaptive SVG/Canvas2D + LTTB Performance Lab (1K to 1M+ points, explicit user run).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const PERF_CODE: &str = r#"use adoreka_kit::prelude::*;

let pts: Vec<f64> = (0..100_000).map(|i| (i as f64 * 0.01).sin() * 50.0 + 100.0).collect();
rsx! {
    chart::Root {
        kind: ChartKind::Area,
        renderer: RendererMode::Auto,
        downsample_mode: DownsampleMode::Adaptive,
        max_points: Some(500),
        numeric_series: vec![NumericSeries::new("Telemetry", pts)],
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;

#[derive(Clone, PartialEq, Eq)]
struct BenchRun {
    points: usize,
    renderer: &'static str,
    lttb_cap: &'static str,
    kind: &'static str,
    series: usize,
    buckets: usize,
    ops: usize,
}

/// Interactive Performance Lab demonstrating LTTB downsampling & adaptive SVG/Canvas switching.
#[component]
pub fn ChartsPerfLabPage() -> Element {
    let mut point_count = use_signal(|| 10_000_usize);
    let mut renderer = use_signal(|| RendererMode::Auto);
    let mut lttb_cap = use_signal(|| Some(500_usize));
    let mut kind = use_signal(|| ChartKind::Area);
    let mut series_count = use_signal(|| 1_usize);
    let mut history = use_signal(Vec::<BenchRun>::new);
    let mut styled = use_signal(|| true);

    let count = *point_count.read();
    let cur_renderer = *renderer.read();
    let cur_cap = *lttb_cap.read();
    let cur_kind = *kind.read();
    let cur_series = *series_count.read();
    let is_styled = *styled.read();

    let num_series = generate_numeric_series(count, cur_series);
    let mut cfg = SceneConfig::default();
    cfg.kind = cur_kind;
    let ds_mode = if cur_cap.is_some() { DownsampleMode::Adaptive } else { DownsampleMode::None };
    cfg.downsample_mode = ds_mode;
    cfg.max_points = cur_cap;
    let empty_hidden = std::collections::BTreeSet::new();
    let refs: Vec<NumericSeriesRef<'_>> = num_series.iter().map(NumericSeries::as_ref).collect();
    let scene_stats = adoreka_kit::charts::core::scene::build_chart_scene_data(
        ChartData::Numeric(&refs),
        &empty_hidden,
        &cfg,
    );
    let total_points = count.saturating_mul(cur_series);
    let use_canvas = should_use_canvas(cur_renderer, &scene_stats, 1_500);
    let backend_label = if use_canvas { "Canvas2D (wasm32) / SVG fallback" } else { "Pure SVG" };
    let backend_short = if use_canvas { "Canvas2D".to_owned() } else { "SVG".to_owned() };

    let runs = history.read().clone();

    rsx! {
        section { id: "perf-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Scale & Telemetry",
                title: "Performance Lab (LTTB + Adaptive Canvas)",
                description: "Stress-test columnar NumericSeries with adaptive LTTB downsampling and automatic SVG-to-Canvas2D switching (threshold: 1,500 buckets). Runs strictly on user demand per WCAG 2.2.2.",
            }
        }
        section { id: "perf-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Columnar Benchmark Stage",
                code: PERF_CODE,
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Points/Series"),
                        DemoControlButton { active: count == 1_000, on_click: move |()| point_count.set(1_000), label: "1K" }
                        DemoControlButton { active: count == 10_000, on_click: move |()| point_count.set(10_000), label: "10K" }
                        DemoControlButton { active: count == 100_000, on_click: move |()| point_count.set(100_000), label: "100K" }
                    }
                    DemoControlGroup {
                        label: Some("LTTB Cap"),
                        DemoControlButton { active: cur_cap == Some(200), on_click: move |()| lttb_cap.set(Some(200)), label: "200" }
                        DemoControlButton { active: cur_cap == Some(500), on_click: move |()| lttb_cap.set(Some(500)), label: "500" }
                        DemoControlButton { active: cur_cap == Some(1_000), on_click: move |()| lttb_cap.set(Some(1_000)), label: "1K" }
                        DemoControlButton { active: cur_cap.is_none(), on_click: move |()| lttb_cap.set(None), label: "Off" }
                    }
                    DemoControlGroup {
                        label: Some("Renderer"),
                        DemoControlButton { active: cur_renderer == RendererMode::Auto, on_click: move |()| renderer.set(RendererMode::Auto), label: "Auto" }
                        DemoControlButton { active: cur_renderer == RendererMode::Svg, on_click: move |()| renderer.set(RendererMode::Svg), label: "SVG" }
                        DemoControlButton { active: cur_renderer == RendererMode::Canvas, on_click: move |()| renderer.set(RendererMode::Canvas), label: "Canvas2D" }
                    }
                }),
                div { class: "ak-wm-pill-row",
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_kind == ChartKind::Area { "true" } else { "false" }, onclick: move |_| kind.set(ChartKind::Area), "Area" }
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_kind == ChartKind::Line { "true" } else { "false" }, onclick: move |_| kind.set(ChartKind::Line), "Line" }
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_kind == ChartKind::Bar { "true" } else { "false" }, onclick: move |_| kind.set(ChartKind::Bar), "Bar" }
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_series == 1 { "true" } else { "false" }, onclick: move |_| series_count.set(1), "1 Series" }
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_series == 2 { "true" } else { "false" }, onclick: move |_| series_count.set(2), "2 Series" }
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_series == 4 { "true" } else { "false" }, onclick: move |_| series_count.set(4), "4 Series" }
                    button {
                        r#type: "button",
                        class: "ak-wm-pill",
                        onclick: move |_| {
                            let cap_lbl = match cur_cap {
                                Some(200) => "200",
                                Some(500) => "500",
                                Some(1_000) => "1K",
                                _ => "Off",
                            };
                            history.with_mut(|list| {
                                list.insert(
                                    0,
                                    BenchRun {
                                        points: total_points,
                                        renderer: match cur_renderer {
                                            RendererMode::Svg => "SVG",
                                            RendererMode::Canvas => "Canvas2D",
                                            _ => "Auto",
                                        },
                                        lttb_cap: cap_lbl,
                                        kind: match cur_kind {
                                            ChartKind::Line => "Line",
                                            ChartKind::Bar => "Bar",
                                            _ => "Area",
                                        },
                                        series: cur_series,
                                        buckets: scene_stats.hit_buckets.len(),
                                        ops: scene_stats.ops.len(),
                                    },
                                );
                                list.truncate(8);
                            });
                        },
                        "Record Snapshot"
                    }
                    span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary); margin-inline-start: auto;", "{backend_label}" }
                }
                div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 0.625rem; margin-bottom: 0.75rem;",
                    MetricChip { label: "Input Points", value: format!("{total_points}") }
                    MetricChip { label: "Rendered Buckets", value: format!("{}", scene_stats.hit_buckets.len()) }
                    MetricChip { label: "Scene IR Ops", value: format!("{}", scene_stats.ops.len()) }
                    MetricChip { label: "Selected Backend", value: backend_short }
                }
                div { class: if is_styled { "adoreka-styled" } else { "" }, style: "width: 100%;",
                    chart::Root {
                        kind: cur_kind,
                        renderer: cur_renderer,
                        downsample_mode: ds_mode,
                        max_points: cur_cap,
                        numeric_series: num_series,
                        chart::Header {
                            chart::Title { "Telemetry ({total_points} points)" }
                            chart::Legend {}
                        }
                        chart::Canvas {}
                        chart::Tooltip {}
                    }
                }
            }
        }
        if !runs.is_empty() {
            section { id: "perf-history", class: "dx-doc-section",
                h2 { class: "dx-h2", "Recorded Snapshots" }
                div { style: "overflow-x: auto;",
                    table { class: "kit-api-table",
                        thead { tr { th { "Points" } th { "Series" } th { "Kind" } th { "Renderer" } th { "LTTB" } th { "Buckets" } th { "Ops" } } }
                        tbody {
                            for (i, r) in runs.iter().enumerate() {
                                tr { key: "{i}",
                                    td { "{r.points}" }
                                    td { "{r.series}" }
                                    td { "{r.kind}" }
                                    td { "{r.renderer}" }
                                    td { "{r.lttb_cap}" }
                                    td { "{r.buckets}" }
                                    td { "{r.ops}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn MetricChip(label: &'static str, value: String) -> Element {
    rsx! {
        div { style: "padding: 0.625rem 0.75rem; border: 1px solid var(--kit-border); border-radius: 8px; background: var(--kit-surface);",
            div { style: "font-size: 0.6875rem; color: var(--kit-fg-muted);", "{label}" }
            div { style: "font-size: 1rem; font-weight: 700; color: var(--kit-fg);", "{value}" }
        }
    }
}

fn generate_numeric_series(count: usize, series_count: usize) -> Vec<NumericSeries> {
    let sample = count.min(20_000);
    (0..series_count)
        .map(|s| {
            let phase = f64::from(u32::try_from(s).unwrap_or(0)) * 1.1;
            let vals: Vec<f64> = (0..sample)
                .map(|i| {
                    let t = f64::from(u32::try_from(i).unwrap_or(0));
                    (t * 0.04 + phase).sin().mul_add(32.0, (t * 0.005).cos().mul_add(18.0, 100.0))
                })
                .collect();
            NumericSeries::new(format!("Node {}", s + 1), vals)
        })
        .collect()
}
