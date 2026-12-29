//! Interactive live WASM preview window rendered in the split `LandingHero` right column.

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const HERO_STYLED_CODE: &str = r#"// Styled: wrap with `.adoreka-styled` (add your own CSS or preview theme)
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::StackedArea,
        renderer: RendererMode::Auto,
        series,
        y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
        chart::Header {
            chart::Title { "SaaS Revenue Trajectory" }
            chart::Legend {}
        }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;

const HERO_HEADLESS_CODE: &str = r#"// Headless: zero CSS overhead — bring your own styles or Tailwind
chart::Root {
    kind: ChartKind::StackedArea,
    renderer: RendererMode::Auto,
    series,
    y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
    chart::Header {
        chart::Title { "SaaS Revenue Trajectory" }
        chart::Legend {}
    }
    chart::Canvas {}
    chart::Tooltip {}
}"#;

/// Compact, interactive pure-Rust `PreviewWindow` displayed in the hero right column.
#[component]
pub fn HeroLivePreview() -> Element {
    let mut bar_mode = use_signal(|| false);
    let mut styled = use_signal(|| true);
    let is_bar = *bar_mode.read();
    let is_styled = *styled.read();

    let series = vec![
        ChartSeries::new(
            "MRR",
            vec![
                DataPoint::new("Jan", 118.0),
                DataPoint::new("Feb", 146.0),
                DataPoint::new("Mar", 184.0),
                DataPoint::new("Apr", 229.0),
                DataPoint::new("May", 276.0),
            ],
        ),
        ChartSeries::new(
            "Enterprise",
            vec![
                DataPoint::new("Jan", 64.0),
                DataPoint::new("Feb", 78.0),
                DataPoint::new("Mar", 102.0),
                DataPoint::new("Apr", 134.0),
                DataPoint::new("May", 168.0),
            ],
        ),
    ];

    rsx! {
        div { class: "ak-hero-window-wrap",
            PreviewWindow {
                title: "Live WASM · adoreka-kit",
                code: HERO_STYLED_CODE,
                headless_code: Some(HERO_HEADLESS_CODE),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                viewport_controls: false,
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Chart"),
                        DemoControlButton {
                            label: "Area",
                            active: !is_bar,
                            on_click: move |()| bar_mode.set(false),
                        }
                        DemoControlButton {
                            label: "Bar",
                            active: is_bar,
                            on_click: move |()| bar_mode.set(true),
                        }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind: if is_bar { ChartKind::Bar } else { ChartKind::StackedArea },
                        renderer: RendererMode::Auto,
                        series,
                        y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
                        chart::Header {
                            chart::Title { "SaaS Revenue Trajectory" }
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
