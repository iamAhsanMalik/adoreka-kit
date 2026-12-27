//! Modular Charts Page 5: Candlestick, OHLC Bar, Heikin-Ashi, Volume, SMA/EMA/Bollinger & Brush.

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::snippets::chart_snippets;
use crate::docs_components::ChartReferenceSections;

/// Financial Candlestick & OHLC Bar documentation page.
#[component]
pub fn ChartsFinancialPage() -> Element {
    let preset = use_signal(|| "1m");
    let ohlc = use_signal(|| false);
    let mut ha_mode = use_signal(|| false);
    let mut show_volume = use_signal(|| true);
    let mut show_sma = use_signal(|| false);
    let mut show_ema = use_signal(|| false);
    let mut show_bb = use_signal(|| false);
    let mut show_sr = use_signal(|| false);
    let renderer = use_signal(|| RendererMode::Auto);
    let mut brush_range = use_signal(|| None::<(usize, usize)>);
    let mut readout = use_signal(|| "Click a candle to inspect".to_owned());
    let mut styled = use_signal(|| true);

    let cur_preset = *preset.read();
    let is_ohlc = *ohlc.read();
    let is_ha = *ha_mode.read();
    let vol_on = *show_volume.read();
    let sma_on = *show_sma.read();
    let ema_on = *show_ema.read();
    let bb_on = *show_bb.read();
    let sr_on = *show_sr.read();
    let cur_renderer = *renderer.read();
    let is_styled = *styled.read();
    let (styled_code, headless_code) = chart_snippets(ChartKind::Candlestick);

    let (raw_candles, raw_volumes) = sample_candles(cur_preset);
    let candles = if is_ha { heikin_ashi(&raw_candles) } else { raw_candles.clone() };
    let volumes = if vol_on { raw_volumes } else { Vec::new() };
    let mut overlay_series = Vec::new();
    if sma_on {
        overlay_series.push(candle_sma(&raw_candles, 5));
    }
    if ema_on {
        overlay_series.push(candle_ema(&raw_candles, 5));
    }
    if bb_on {
        overlay_series.extend(candle_bollinger_bands(&raw_candles, 5, 2.0));
    }
    let reference_lines = if sr_on {
        vec![
            ReferenceLine::new(103.0).with_label("Support $103"),
            ReferenceLine::new(124.0).with_label("Resistance $124"),
        ]
    } else {
        Vec::new()
    };

    rsx! {
        section { id: "financial-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Financial (OHLC)",
                title: "Candlestick, OHLC & Indicators",
                description: "Pure-Rust OHLC candles and bars with 1W/1M/Volatile datasets, Heikin-Ashi smoothing, synchronized volume pane, SMA(5), EMA(5), Bollinger Bands, Support/Resistance lines, and drag brush zoom.",
            }
        }

        section { id: "financial-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Financial OHLC Stage",
                code: styled_code,
                headless_code: Some(headless_code),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(render_financial_toolbar(preset, ohlc, renderer, brush_range, cur_preset, is_ohlc, cur_renderer)),
                div { class: "ak-wm-pill-row", role: "group", "aria-label": "Financial indicators",
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if is_ha { "true" } else { "false" }, onclick: move |_| ha_mode.set(!is_ha), "Heikin-Ashi" }
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if vol_on { "true" } else { "false" }, onclick: move |_| show_volume.set(!vol_on), "Volume Pane" }
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if sma_on { "true" } else { "false" }, onclick: move |_| show_sma.set(!sma_on), "SMA(5)" }
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if ema_on { "true" } else { "false" }, onclick: move |_| show_ema.set(!ema_on), "EMA(5)" }
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if bb_on { "true" } else { "false" }, onclick: move |_| show_bb.set(!bb_on), "Bollinger Bands" }
                    button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if sr_on { "true" } else { "false" }, onclick: move |_| show_sr.set(!sr_on), "Support / Resistance" }
                    if brush_range.read().is_some() {
                        button { r#type: "button", class: "ak-wm-pill", onclick: move |_| brush_range.set(None), "Reset Zoom" }
                    }
                    span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary); margin-inline-start: auto;", "{readout.read()}" }
                }
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind: ChartKind::Candlestick,
                        renderer: cur_renderer,
                        candles,
                        candle_volumes: volumes,
                        series: overlay_series,
                        reference_lines,
                        brush_enabled: true,
                        brush_range: Some(brush_range),
                        candle_style: if is_ohlc { CandleStyle::OhlcBar } else { CandleStyle::Candlestick },
                        on_select: move |ev: ChartSelectEvent| {
                            readout.set(ev.label.map_or_else(
                                || "Selection cleared".to_owned(),
                                |lbl| format!("Selected candle: {lbl}"),
                            ));
                        },
                        chart::Header {
                            chart::Title { "ADRK / USD" }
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

fn render_financial_toolbar(
    mut preset: Signal<&'static str>,
    mut ohlc: Signal<bool>,
    mut renderer: Signal<RendererMode>,
    mut brush_range: Signal<Option<(usize, usize)>>,
    cur_preset: &'static str,
    is_ohlc: bool,
    cur_renderer: RendererMode,
) -> Element {
    rsx! {
        DemoControlGroup { label: Some("Dataset"),
            DemoControlButton { active: cur_preset == "1w", on_click: move |()| { preset.set("1w"); brush_range.set(None); }, label: "1W" }
            DemoControlButton { active: cur_preset == "1m", on_click: move |()| { preset.set("1m"); brush_range.set(None); }, label: "1M (20d)" }
            DemoControlButton { active: cur_preset == "vol", on_click: move |()| { preset.set("vol"); brush_range.set(None); }, label: "Volatile" }
        }
        DemoControlGroup { label: Some("Style"),
            DemoControlButton { active: !is_ohlc, on_click: move |()| ohlc.set(false), label: "Candlestick" }
            DemoControlButton { active: is_ohlc, on_click: move |()| ohlc.set(true), label: "OHLC Bar" }
        }
        DemoControlGroup { label: Some("Renderer"),
            DemoControlButton { active: cur_renderer == RendererMode::Auto, on_click: move |()| renderer.set(RendererMode::Auto), label: "Auto" }
            DemoControlButton { active: cur_renderer == RendererMode::Svg, on_click: move |()| renderer.set(RendererMode::Svg), label: "SVG" }
            DemoControlButton { active: cur_renderer == RendererMode::Canvas, on_click: move |()| renderer.set(RendererMode::Canvas), label: "Canvas2D" }
        }
    }
}

fn sample_candles(preset: &str) -> (Vec<Candle>, Vec<f64>) {
    let base: Vec<(f64, f64, f64, f64, f64)> = match preset {
        "1w" => vec![
            (108.0, 112.0, 106.5, 110.5, 1650.0),
            (110.5, 114.2, 109.0, 113.0, 1890.0),
            (113.0, 115.0, 109.8, 111.2, 2120.0),
            (111.2, 116.4, 110.4, 115.8, 2410.0),
            (115.8, 119.0, 114.2, 118.4, 2760.0),
        ],
        "vol" => vec![
            (112.0, 121.0, 102.0, 118.0, 4120.0),
            (118.0, 125.0, 108.0, 109.5, 4890.0),
            (109.5, 116.0, 99.0, 102.4, 5210.0),
            (102.4, 119.0, 100.5, 116.8, 4640.0),
            (116.8, 127.0, 112.0, 124.2, 5120.0),
            (124.2, 128.5, 109.0, 111.4, 4950.0),
            (111.4, 123.0, 106.5, 120.5, 4380.0),
            (120.5, 129.0, 114.0, 126.2, 4720.0),
            (126.2, 130.0, 113.5, 115.0, 5340.0),
            (115.0, 124.8, 111.2, 122.9, 4560.0),
        ],
        _ => (0..20)
            .map(|i| {
                let d = f64::from(i);
                let open = (d * 0.55).sin().mul_add(4.0, d.mul_add(0.65, 102.0));
                let delta = (d * 1.1).cos() * 3.8;
                let close = open + delta;
                let high = open.max(close) + 2.2 + (d * 0.9).sin().abs() * 1.5;
                let low = open.min(close) - 2.0 - (d * 0.7).cos().abs() * 1.4;
                let vol = (d * 0.8).sin().mul_add(650.0, d.mul_add(85.0, 1800.0));
                (open, high, low, close, vol)
            })
            .collect(),
    };
    let candles = base
        .iter()
        .enumerate()
        .map(|(i, &(o, h, l, c, _))| Candle::new(format!("D{}", i + 1), o, h, l, c))
        .collect();
    let volumes = base.into_iter().map(|(_, _, _, _, v)| v).collect();
    (candles, volumes)
}
