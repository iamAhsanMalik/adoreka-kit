//! PR #38 SSR tests for `chart::Empty`, `chart::BrushSlider`, axis titles, and X references.

use adoreka_charts::prelude::*;
use dioxus::prelude::*;

fn sample_series() -> Vec<ChartSeries> {
    vec![ChartSeries::new(
        "Revenue",
        vec![
            DataPoint::new("0", 10.0),
            DataPoint::new("1", 25.0),
            DataPoint::new("2", 40.0),
            DataPoint::new("3", 35.0),
        ],
    )]
}

#[test]
fn empty_force_renders_default_text() {
    #[component]
    fn App() -> Element {
        rsx! {
            chart::Root {
                kind: ChartKind::Line,
                series: sample_series(),
                chart::Empty { force: true }
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(html.contains("data-chart-empty"));
    assert!(html.contains("No data available"));
}

#[test]
fn brush_slider_hidden_when_disabled_and_sets_aria_valuetext_when_enabled() {
    #[component]
    fn DisabledApp() -> Element {
        rsx! {
            chart::Root {
                kind: ChartKind::Line,
                series: sample_series(),
                brush_enabled: false,
                chart::BrushSlider {}
            }
        }
    }

    let disabled_html = dioxus_ssr::render_element(rsx! { DisabledApp {} });
    assert!(!disabled_html.contains("data-chart-brush-slider"));

    #[component]
    fn EnabledApp() -> Element {
        rsx! {
            chart::Root {
                kind: ChartKind::Line,
                series: sample_series(),
                brush_enabled: true,
                chart::BrushSlider {}
            }
        }
    }

    let enabled_html = dioxus_ssr::render_element(rsx! { EnabledApp {} });
    assert!(enabled_html.contains("data-chart-brush-slider"));
    assert!(enabled_html.contains(r#"aria-valuetext="Start index 1 of 4""#));
    assert!(enabled_html.contains(r#"aria-valuetext="End index 4 of 4""#));
}

#[test]
fn root_forwards_axis_titles_and_x_axis_reference_line() {
    #[component]
    fn App() -> Element {
        rsx! {
            chart::Root {
                kind: ChartKind::Line,
                x_scale: XScaleKind::Linear,
                series: sample_series(),
                x_axis_title: Some("Day".to_string()),
                y_axis_title: Some("Units".to_string()),
                reference_lines: vec![ReferenceLine::new(2.0).on_x_axis().with_label("Cutoff")],
                chart::Canvas {}
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(html.contains("Day"));
    assert!(html.contains("Units"));
    assert!(html.contains("Cutoff"));
}
