//! SSR smoke tests for PR #35 features: `chart::BrushSlider`, `chart::Empty`,
//! composed `SeriesKind` marks, and `world_map::Root` `RendererMode::Canvas` fallback.

use adoreka_charts::prelude::*;
use dioxus::prelude::*;

#[test]
fn ssr_renders_composed_chart_brush_slider_and_empty_state() {
    #[component]
    fn ComposedDemo() -> Element {
        let series = vec![
            ChartSeries::new(
                "Revenue",
                vec![
                    DataPoint::new("Q1", 100.0),
                    DataPoint::new("Q2", 145.0),
                    DataPoint::new("Q3", 130.0),
                    DataPoint::new("Q4", 180.0),
                ],
            )
            .with_kind(SeriesKind::Bar),
            ChartSeries::new(
                "Margin",
                vec![
                    DataPoint::new("Q1", 20.0),
                    DataPoint::new("Q2", 26.0),
                    DataPoint::new("Q3", 23.0),
                    DataPoint::new("Q4", 31.0),
                ],
            )
            .with_kind(SeriesKind::Line)
            .with_y_axis(YAxisSide::Right),
        ];
        rsx! {
            chart::Root { kind: ChartKind::Line, series, brush_enabled: true,
                chart::Canvas {}
                chart::BrushSlider {}
                chart::Empty {}
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { ComposedDemo {} });
    assert!(html.contains("data-chart-brush-slider"));
    assert!(html.contains("Brush range start"));
    assert!(html.contains("Brush range end"));
    assert!(!html.contains("data-chart-empty"));
}

#[test]
fn ssr_renders_chart_empty_when_no_series() {
    #[component]
    fn EmptyDemo() -> Element {
        rsx! {
            chart::Root { kind: ChartKind::Bar, series: Vec::new(),
                chart::Canvas {}
                chart::Empty { "No metrics yet" }
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { EmptyDemo {} });
    assert!(html.contains("data-chart-empty"));
    assert!(html.contains("role=\"status\""));
    assert!(html.contains("No metrics yet"));
}

#[cfg(feature = "world-map")]
#[test]
fn ssr_world_map_canvas_mode_falls_back_to_svg() {
    #[component]
    fn MapCanvasDemo() -> Element {
        rsx! {
            world_map::Root { renderer: RendererMode::Canvas,
                world_map::Canvas {}
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { MapCanvasDemo {} });
    assert!(html.contains("data-world-map-canvas"));
    assert!(html.contains("data-renderer=\"svg\""));
}
