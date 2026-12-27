//! Client-side Charts Data Studio (CSV/TSV/JSON paste, auto-schema inference, live codegen).

mod codegen;
mod infer;
mod parser;
mod samples;

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use self::codegen::generate_snippet;
use self::infer::{StudioMode, build_studio_data, profile_columns, suggest_mode};
use self::parser::parse_table;
use self::samples::SAMPLES;

/// Interactive client-side Data Studio page (1 live visualization mount at once).
#[component]
pub fn ChartsStudioPage() -> Element {
    let raw_input =
        use_signal(|| SAMPLES.first().map_or_else(String::new, |s| s.content.to_owned()));
    let active_sample = use_signal(|| SAMPLES.first().map_or("", |s| s.id));
    let has_header = use_signal(|| true);
    let override_mode = use_signal(|| None::<StudioMode>);
    let chart_kind = use_signal(|| ChartKind::Area);
    let curve = use_signal(|| CurveKind::Monotone);
    let renderer = use_signal(|| RendererMode::Auto);
    let scale = use_signal(|| ChoroplethScale::Log);
    let mut styled = use_signal(|| true);

    let input_text = raw_input.read().clone();
    let cur_sample = *active_sample.read();
    let header_on = *has_header.read();
    let is_styled = *styled.read();
    let cur_curve = *curve.read();
    let cur_renderer = *renderer.read();
    let cur_scale = *scale.read();

    let parsed = parse_table(&input_text, header_on);
    let (active_mode, active_kind, profiles, built, format_label, row_count, preview_rows, err_msg) =
        match &parsed {
            Ok(table) => {
                let profs = profile_columns(table);
                let (auto_mode, auto_kind) = suggest_mode(&profs);
                let m = override_mode.read().unwrap_or(auto_mode);
                let k = if override_mode.read().is_some() { *chart_kind.read() } else { auto_kind };
                let data = build_studio_data(table, &profs, m, k);
                let preview: Vec<(Vec<String>, usize)> =
                    table.rows.iter().take(6).cloned().enumerate().map(|(i, r)| (r, i)).collect();
                let suffix = if table.truncated { " (capped at 5k)" } else { "" };
                let fmt_lbl = if suffix.is_empty() { table.format.label() } else { "CSV (capped)" };
                (m, k, profs, data, fmt_lbl, table.rows.len(), preview, None)
            }
            Err(e) => (
                StudioMode::Chart,
                *chart_kind.read(),
                Vec::new(),
                infer::BuiltStudioData::default(),
                "ERR",
                0,
                Vec::new(),
                Some(e.clone()),
            ),
        };
    let generated = generate_snippet(active_mode, active_kind, cur_curve, cur_renderer, cur_scale);

    rsx! {
        section { id: "studio-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Interactive Lab",
                title: "Data Studio (CSV / TSV / JSON)",
                description: "Paste any delimited dataset or flat JSON array to auto-infer column types, map onto Charts or 177-country WorldMap, preview parsed rows, and copy generated Dioxus 0.8 rsx! code.",
            }
        }
        {render_studio_presets(raw_input, override_mode, active_sample, has_header, &input_text, cur_sample, header_on, format_label, row_count, &profiles, err_msg)}
        section { id: "studio-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Live Visualization & Generated Rust Code",
                code: "/* Copy the generated snippet below */",
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(render_studio_toolbar(override_mode, chart_kind, renderer, scale, active_mode, active_kind, cur_renderer, cur_scale)),
                div { class: if is_styled { "adoreka-styled" } else { "" }, style: "width: 100%;",
                    {render_studio_canvas(active_mode, active_kind, cur_curve, cur_renderer, cur_scale, built)}
                }
            }
        }
        {render_studio_codegen(curve, cur_curve, &generated, &profiles, preview_rows)}
    }
}

// Helper forwards reactive studio signals cleanly without bloating `ChartsStudioPage`.
#[allow(clippy::too_many_arguments)]
fn render_studio_presets(
    mut raw_input: Signal<String>,
    mut override_mode: Signal<Option<StudioMode>>,
    mut active_sample: Signal<&'static str>,
    mut has_header: Signal<bool>,
    input_text: &str,
    cur_sample: &'static str,
    header_on: bool,
    format_label: &str,
    row_count: usize,
    profiles: &[infer::ColumnProfile],
    err_msg: Option<String>,
) -> Element {
    rsx! {
        section { id: "studio-presets", class: "dx-doc-section",
            div { class: "ak-wm-pill-row", role: "group", "aria-label": "Sample datasets",
                for s in SAMPLES {
                    button {
                        key: "{s.id}", r#type: "button", class: "ak-wm-pill",
                        "aria-pressed": if cur_sample == s.id { "true" } else { "false" }, title: s.hint,
                        onclick: move |_| { raw_input.set(s.content.to_owned()); active_sample.set(s.id); override_mode.set(None); },
                        "{s.label}"
                    }
                }
            }
            div { style: "display: flex; flex-direction: column; gap: 0.5rem; margin-top: 0.625rem;",
                label { r#for: "studio-textarea", style: "font-size: 0.75rem; font-weight: 600; color: var(--kit-fg-secondary);",
                    "Raw Dataset ({format_label} · {row_count} rows)"
                }
                textarea {
                    id: "studio-textarea", rows: "6", value: "{input_text}",
                    style: "width: 100%; padding: 0.625rem; border: 1px solid var(--kit-border-strong); border-radius: 8px; background: var(--kit-surface); color: var(--kit-fg); font-family: var(--kit-font-mono); font-size: 0.75rem;",
                    oninput: move |e| raw_input.set(e.value()),
                }
                div { class: "ak-wm-pill-row",
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if header_on { "true" } else { "false" }, onclick: move |_| has_header.set(!header_on),
                        if header_on { "Header Row: On" } else { "Header Row: Off" }
                    }
                    for p in profiles {
                        span { key: "{p.index}", style: "padding: 0.1875rem 0.5rem; border: 1px solid var(--kit-border); border-radius: 999px; font-size: 0.75rem; color: var(--kit-fg-secondary);", "{p.name}: {p.kind.badge()}" }
                    }
                }
            }
            if let Some(msg) = err_msg { Callout { kind: CalloutKind::Warning, title: "Parse Error", "{msg}" } }
        }
    }
}

// Helper builds the PreviewWindow toolbar control groups for the active studio mode.
#[allow(clippy::too_many_arguments)]
fn render_studio_toolbar(
    mut override_mode: Signal<Option<StudioMode>>,
    mut chart_kind: Signal<ChartKind>,
    mut renderer: Signal<RendererMode>,
    mut scale: Signal<ChoroplethScale>,
    active_mode: StudioMode,
    active_kind: ChartKind,
    cur_renderer: RendererMode,
    cur_scale: ChoroplethScale,
) -> Element {
    rsx! {
        DemoControlGroup { label: Some("Mode"),
            DemoControlButton { active: active_mode == StudioMode::Chart, on_click: move |()| override_mode.set(Some(StudioMode::Chart)), label: "Chart" }
            DemoControlButton { active: active_mode == StudioMode::WorldMapChoropleth, on_click: move |()| override_mode.set(Some(StudioMode::WorldMapChoropleth)), label: "Choropleth" }
            DemoControlButton { active: active_mode == StudioMode::WorldMapMarkers, on_click: move |()| override_mode.set(Some(StudioMode::WorldMapMarkers)), label: "Markers" }
        }
        if active_mode == StudioMode::Chart {
            DemoControlGroup { label: Some("Kind"),
                DemoControlButton { active: active_kind == ChartKind::Area, on_click: move |()| { override_mode.set(Some(StudioMode::Chart)); chart_kind.set(ChartKind::Area); }, label: "Area" }
                DemoControlButton { active: active_kind == ChartKind::Line, on_click: move |()| { override_mode.set(Some(StudioMode::Chart)); chart_kind.set(ChartKind::Line); }, label: "Line" }
                DemoControlButton { active: active_kind == ChartKind::Bar, on_click: move |()| { override_mode.set(Some(StudioMode::Chart)); chart_kind.set(ChartKind::Bar); }, label: "Bar" }
                DemoControlButton { active: active_kind == ChartKind::Candlestick, on_click: move |()| { override_mode.set(Some(StudioMode::Chart)); chart_kind.set(ChartKind::Candlestick); }, label: "OHLC" }
                DemoControlButton { active: active_kind == ChartKind::Waterfall, on_click: move |()| { override_mode.set(Some(StudioMode::Chart)); chart_kind.set(ChartKind::Waterfall); }, label: "Waterfall" }
            }
            DemoControlGroup { label: Some("Renderer"),
                DemoControlButton { active: cur_renderer == RendererMode::Auto, on_click: move |()| renderer.set(RendererMode::Auto), label: "Auto" }
                DemoControlButton { active: cur_renderer == RendererMode::Svg, on_click: move |()| renderer.set(RendererMode::Svg), label: "SVG" }
                DemoControlButton { active: cur_renderer == RendererMode::Canvas, on_click: move |()| renderer.set(RendererMode::Canvas), label: "Canvas2D" }
            }
        } else if active_mode == StudioMode::WorldMapChoropleth {
            DemoControlGroup { label: Some("Scale"),
                DemoControlButton { active: cur_scale == ChoroplethScale::Linear, on_click: move |()| scale.set(ChoroplethScale::Linear), label: "Linear" }
                DemoControlButton { active: cur_scale == ChoroplethScale::Log, on_click: move |()| scale.set(ChoroplethScale::Log), label: "Log" }
                DemoControlButton { active: cur_scale == ChoroplethScale::Quantile, on_click: move |()| scale.set(ChoroplethScale::Quantile), label: "Quantile" }
            }
        }
    }
}

fn render_studio_canvas(
    active_mode: StudioMode,
    active_kind: ChartKind,
    cur_curve: CurveKind,
    cur_renderer: RendererMode,
    cur_scale: ChoroplethScale,
    built: infer::BuiltStudioData,
) -> Element {
    match active_mode {
        StudioMode::WorldMapChoropleth => rsx! {
            world_map::Root {
                initial_projection: MapProjection::Globe, auto_rotate: false,
                choropleth_scale: cur_scale, country_values: built.country_values,
                world_map::Controls {} world_map::Canvas {}
                world_map::CountryCard { placement: InspectorPlacement::TopRight }
                world_map::Legend {} world_map::Tooltip {}
            }
        },
        StudioMode::WorldMapMarkers => rsx! {
            world_map::Root {
                initial_projection: MapProjection::Globe, auto_rotate: false, markers: built.markers,
                world_map::Controls {} world_map::Canvas {} world_map::Tooltip {}
            }
        },
        StudioMode::Chart => rsx! {
            chart::Root {
                kind: active_kind, curve: cur_curve, renderer: cur_renderer,
                series: built.series, candles: built.candles, waterfall_totals: built.waterfall_totals,
                chart::Header { chart::Title { "Studio Live Preview" } chart::Legend {} }
                chart::Canvas {} chart::Tooltip {}
            }
        },
    }
}

fn render_studio_codegen(
    mut curve: Signal<CurveKind>,
    cur_curve: CurveKind,
    generated: &str,
    profiles: &[infer::ColumnProfile],
    preview_rows: Vec<(Vec<String>, usize)>,
) -> Element {
    rsx! {
        section { id: "studio-codegen", class: "dx-doc-section",
            h2 { class: "dx-h2", "Generated Rust Snippet & Table Preview" }
            div { class: "ak-wm-pill-row",
                button { r#type: "button", class: "ak-wm-pill", onclick: move |_| curve.set(match cur_curve { CurveKind::Monotone => CurveKind::Linear, CurveKind::Linear => CurveKind::Step, _ => CurveKind::Monotone }), "Curve: {cur_curve:?}" }
            }
            pre { tabindex: "0", style: "padding: 0.875rem; border: 1px solid var(--kit-border); border-radius: 8px; background: var(--kit-surface); font-family: var(--kit-font-mono); font-size: 0.75rem; overflow-x: auto;", "{generated}" }
            if !preview_rows.is_empty() {
                div { style: "overflow-x: auto; margin-top: 0.75rem;",
                    table { class: "kit-api-table",
                        thead { tr { for p in profiles { th { key: "{p.index}", "{p.name}" } } } }
                        tbody {
                            for (row, idx) in preview_rows {
                                tr { key: "{idx}", for (ci, cell) in row.iter().enumerate() { td { key: "{ci}", "{cell}" } } }
                            }
                        }
                    }
                }
            }
        }
    }
}
