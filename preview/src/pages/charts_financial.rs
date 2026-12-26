//! Modular Charts Page 5: Candlestick, OHLC Bar & Heikin-Ashi (1 live stage).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::snippets::chart_snippets;
use crate::docs_components::ChartReferenceSections;

/// Financial Candlestick & OHLC Bar documentation page.
#[component]
pub fn ChartsFinancialPage() -> Element {
    let mut ohlc = use_signal(|| false);
    let mut ha_mode = use_signal(|| false);
    let mut show_sma = use_signal(|| false);
    let mut styled = use_signal(|| true);

    let is_ohlc = *ohlc.read();
    let is_ha = *ha_mode.read();
    let sma_on = *show_sma.read();
    let is_styled = *styled.read();
    let (styled_code, headless_code) = chart_snippets(ChartKind::Candlestick);

    let raw_candles = sample_candles();
    let candles = if is_ha { heikin_ashi(&raw_candles) } else { raw_candles.clone() };
    let volumes = vec![1200.0, 1850.0, 1420.0, 2310.0, 2650.0, 1980.0, 2410.0, 2890.0];
    let overlay_series = if sma_on { build_sma_overlay(&raw_candles) } else { Vec::new() };

    rsx! {
        section { id: "financial-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Financial (OHLC)",
                title: "Candlestick, OHLC & Heikin-Ashi",
                description: "Pure-Rust OHLC candles and bars with synchronized lower volume pane, Heikin-Ashi smoothing, and SMA indicator helpers.",
            }
        }

        section { id: "financial-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Financial OHLC Stage",
                code: styled_code,
                headless_code: Some(headless_code),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Style"),
                        DemoControlButton { active: !is_ohlc, on_click: move |()| ohlc.set(false), label: "Candlestick" }
                        DemoControlButton { active: is_ohlc, on_click: move |()| ohlc.set(true), label: "OHLC Bar" }
                    }
                    DemoControlGroup {
                        label: Some("Transform"),
                        DemoControlButton { active: !is_ha, on_click: move |()| ha_mode.set(false), label: "Raw OHLC" }
                        DemoControlButton { active: is_ha, on_click: move |()| ha_mode.set(true), label: "Heikin-Ashi" }
                    }
                    DemoControlGroup {
                        label: Some("Indicator"),
                        DemoControlButton { active: !sma_on, on_click: move |()| show_sma.set(false), label: "Off" }
                        DemoControlButton { active: sma_on, on_click: move |()| show_sma.set(true), label: "SMA(3)" }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind: ChartKind::Candlestick,
                        candles,
                        candle_volumes: volumes,
                        series: overlay_series,
                        candle_style: if is_ohlc { CandleStyle::OhlcBar } else { CandleStyle::Candlestick },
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

fn sample_candles() -> Vec<Candle> {
    vec![
        Candle::new("D1", 102.0, 108.5, 100.5, 106.0),
        Candle::new("D2", 106.0, 111.0, 104.0, 109.5),
        Candle::new("D3", 109.5, 112.0, 105.0, 106.2),
        Candle::new("D4", 106.2, 114.8, 105.8, 113.4),
        Candle::new("D5", 113.4, 118.0, 111.2, 116.8),
        Candle::new("D6", 116.8, 119.5, 112.0, 114.0),
        Candle::new("D7", 114.0, 121.2, 113.5, 119.8),
        Candle::new("D8", 119.8, 124.5, 118.0, 123.1),
    ]
}

fn build_sma_overlay(candles: &[Candle]) -> Vec<ChartSeries> {
    vec![candle_sma(candles, 3)]
}
