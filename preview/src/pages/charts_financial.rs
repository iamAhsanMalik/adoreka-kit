//! Modular Charts Page 5: Candlestick & OHLC Bar (1 live interactive stage).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const CANDLE_STYLED_CODE: &str = r#"div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Candlestick,
        candles,
        candle_volumes: volumes,
        candle_style: CandleStyle::Candlestick,
        chart::Header {
            chart::Title { "ADRK / USD" }
            chart::Legend {}
        }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;

const CANDLE_HEADLESS_CODE: &str = r"chart::Root {
    kind: ChartKind::Candlestick,
    candles,
    candle_volumes: volumes,
    candle_style: CandleStyle::Candlestick,
    chart::Canvas {}
    chart::Tooltip {}
}";

/// Financial Candlestick & OHLC documentation page.
#[component]
pub fn ChartsFinancialPage() -> Element {
    let mut ohlc = use_signal(|| false);
    let mut styled = use_signal(|| true);
    let is_ohlc = *ohlc.read();
    let is_styled = *styled.read();

    let candles = vec![
        Candle::new("D1", 102.0, 108.5, 100.5, 106.0),
        Candle::new("D2", 106.0, 111.0, 104.0, 109.5),
        Candle::new("D3", 109.5, 112.0, 105.0, 106.2),
        Candle::new("D4", 106.2, 114.8, 105.8, 113.4),
        Candle::new("D5", 113.4, 118.0, 111.2, 116.8),
        Candle::new("D6", 116.8, 119.5, 112.0, 114.0),
    ];
    let volumes = vec![1200.0, 1850.0, 1420.0, 2310.0, 2650.0, 1980.0];

    rsx! {
        section { id: "financial-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Financial",
                title: "Candlestick & OHLC Bar",
                description: "Financial OHLC price charts with synchronized volume panes and built-in SMA, EMA, Bollinger Bands, and Heikin Ashi helpers.",
            }
        }

        section { id: "financial-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Financial OHLC Stage",
                code: CANDLE_STYLED_CODE,
                headless_code: Some(CANDLE_HEADLESS_CODE),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Style"),
                        DemoControlButton {
                            active: !is_ohlc,
                            on_click: move |()| ohlc.set(false),
                            label: "Candlestick",
                        }
                        DemoControlButton {
                            active: is_ohlc,
                            on_click: move |()| ohlc.set(true),
                            label: "OHLC Bar",
                        }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind: ChartKind::Candlestick,
                        candles,
                        candle_volumes: volumes,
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
    }
}
