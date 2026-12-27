//! Regression tests for PR #51: `GlobalAttributes` forwarding, `WorldMap` dynamic renderer
//! switch, `country_info` ISO2/alias lookup, Candlestick X-reference + axis titles,
//! `HorizontalBar` axis titles, and `raw_dataset_len()` under `join_by_label` + `max_points`.

use adoreka_charts::prelude::*;
use adoreka_charts_core::{Candle, DownsampleMode, ReferenceBand, ReferenceLine};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_with_effects(root: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    for _ in 0..4 {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn chart_components_forward_global_attributes() {
    #[component]
    fn Host() -> Element {
        let series = vec![ChartSeries::new(
            "Revenue",
            vec![
                DataPoint::new("Jan", 10.0),
                DataPoint::new("Feb", 20.0),
                DataPoint::new("Mar", 30.0),
            ],
        )];
        rsx! {
            chart::SyncGroup { "data-test-sync": "yes", id: "sg-1",
                chart::Root {
                    kind: ChartKind::Line,
                    series,
                    brush_enabled: true,
                    chart::Header { "data-test-header": "hdr",
                        chart::Title { "data-test-title": "ttl", "Sales" }
                    }
                    chart::Canvas {}
                    chart::BrushSlider { "data-test-brush": "br" }
                    chart::Empty { force: true, "data-test-empty": "emp" }
                }
            }
        }
    }

    let html = render_with_effects(Host);
    assert!(html.contains("data-test-sync=\"yes\""), "SyncGroup missing attr: {html}");
    assert!(html.contains("id=\"sg-1\""), "SyncGroup missing id: {html}");
    assert!(html.contains("data-test-header=\"hdr\""), "Header missing attr: {html}");
    assert!(html.contains("data-test-title=\"ttl\""), "Title missing attr: {html}");
    assert!(html.contains("data-test-brush=\"br\""), "BrushSlider missing attr: {html}");
    assert!(html.contains("data-test-empty=\"emp\""), "Empty missing attr: {html}");
}

#[test]
fn candlestick_emits_x_references_and_axis_titles() {
    #[component]
    fn Host() -> Element {
        let candles = vec![
            Candle::new("D1", 100.0, 110.0, 95.0, 105.0),
            Candle::new("D2", 105.0, 115.0, 100.0, 112.0),
            Candle::new("D3", 112.0, 118.0, 108.0, 110.0),
            Candle::new("D4", 110.0, 120.0, 105.0, 118.0),
        ];
        let bands = vec![ReferenceBand::new(1.0, 2.0).on_x_axis().with_label("EarningsWindow")];
        let lines = vec![ReferenceLine::new(2.0).on_x_axis().with_label("SplitDay")];
        rsx! {
            chart::Root {
                kind: ChartKind::Candlestick,
                candles,
                reference_bands: bands,
                reference_lines: lines,
                x_axis_title: Some("TradingSession".to_string()),
                y_axis_title: Some("SharePrice".to_string()),
                chart::Canvas {}
            }
        }
    }

    let html = render_with_effects(Host);
    assert!(html.contains("EarningsWindow"), "missing X reference band label: {html}");
    assert!(html.contains("SplitDay"), "missing X reference line label: {html}");
    assert!(html.contains("TradingSession"), "missing X axis title: {html}");
    assert!(html.contains("SharePrice"), "missing Y axis title: {html}");
}

#[test]
fn horizontal_bar_emits_axis_titles() {
    #[component]
    fn Host() -> Element {
        let series = vec![ChartSeries::new(
            "Share",
            vec![DataPoint::new("Alpha", 42.0), DataPoint::new("Beta", 58.0)],
        )];
        rsx! {
            chart::Root {
                kind: ChartKind::HorizontalBar,
                series,
                x_axis_title: Some("PercentShare".to_string()),
                y_axis_title: Some("Segments".to_string()),
                chart::Canvas {}
            }
        }
    }

    let html = render_with_effects(Host);
    assert!(html.contains("PercentShare"), "missing horizontal bar X axis title: {html}");
    assert!(html.contains("Segments"), "missing horizontal bar Y axis title: {html}");
}

#[test]
fn raw_dataset_len_counts_unique_joined_labels_before_lttb() {
    #[component]
    fn Probe() -> Element {
        let ctx = chart::use_chart();
        let raw_len = ctx.raw_dataset_len();
        let bucket_len = ctx.scene.read().hit_buckets.len();
        rsx! {
            span { "data-raw-len": "{raw_len}", "data-bucket-len": "{bucket_len}" }
        }
    }

    #[component]
    fn Host() -> Element {
        let s1: Vec<DataPoint> =
            (0..12).map(|i| DataPoint::new(format!("T{i}"), f64::from(i))).collect();
        let s2: Vec<DataPoint> =
            (6..18).map(|i| DataPoint::new(format!("T{i}"), f64::from(i * 2))).collect();
        let series = vec![ChartSeries::new("A", s1), ChartSeries::new("B", s2)];
        rsx! {
            chart::Root {
                kind: ChartKind::Line,
                series,
                join_by_label: true,
                downsample_mode: DownsampleMode::Lttb,
                max_points: Some(5usize),
                chart::Canvas {}
                Probe {}
            }
        }
    }

    let html = render_with_effects(Host);
    assert!(
        html.contains("data-raw-len=\"18\""),
        "expected pre-LTTB unique joined count 18 (not max=12 or LTTB=5), got: {html}"
    );
    assert!(html.contains("data-bucket-len=\"5\""), "expected LTTB bucket count 5, got: {html}");
}

#[cfg(feature = "world-map")]
#[test]
fn world_map_components_forward_global_attributes() {
    use adoreka_charts::world_map;

    #[component]
    fn SeedSelection() -> Element {
        let mut ctx = world_map::use_world_map();
        use_effect(move || {
            if ctx.selected_country.peek().is_none() {
                ctx.select_country("Brazil");
            }
        });
        rsx! {}
    }

    #[component]
    fn Host() -> Element {
        rsx! {
            world_map::Root {
                world_map::Controls { "data-wm-ctrl": "c1" }
                world_map::CountryCard { "data-wm-card": "c2" }
                world_map::Legend { "data-wm-leg": "c3" }
                world_map::Tooltip { "data-wm-tip": "c4" }
                SeedSelection {}
            }
        }
    }

    let html = render_with_effects(Host);
    assert!(html.contains("data-wm-ctrl=\"c1\""), "Controls missing attr: {html}");
    assert!(html.contains("data-wm-card=\"c2\""), "CountryCard missing attr: {html}");
    assert!(html.contains("data-wm-leg=\"c3\""), "Legend missing attr: {html}");
    assert!(html.contains("data-wm-tip=\"c4\""), "Tooltip missing attr: {html}");
}

#[cfg(feature = "world-map")]
#[test]
fn world_map_country_info_resolves_iso2_aliases_and_renderer_switch() {
    use adoreka_charts::world_map;
    use adoreka_charts_core::RendererMode;
    use std::collections::HashMap;

    #[component]
    fn Probe() -> Element {
        let ctx = world_map::use_world_map();
        let us = ctx.country_info("United States of America").and_then(|c| c.metric_value);
        let uk = ctx.country_info("United Kingdom").and_then(|c| c.metric_value);
        let renderer = *ctx.renderer.read();
        rsx! {
            span {
                "data-us-val": "{us:?}",
                "data-uk-val": "{uk:?}",
                "data-req-renderer": if renderer == RendererMode::Canvas { "canvas" } else { "svg" },
            }
        }
    }

    #[component]
    fn Host() -> Element {
        let mut renderer = use_signal(|| RendererMode::Svg);
        let mut switched = use_signal(|| false);
        use_effect(move || {
            if !*switched.peek() {
                switched.set(true);
                renderer.set(RendererMode::Canvas);
            }
        });
        let mut values = HashMap::new();
        values.insert("US".to_string(), 123.5);
        values.insert("UK".to_string(), 77.25);
        rsx! {
            world_map::Root {
                renderer,
                country_values: values,
                world_map::Canvas {}
                Probe {}
            }
        }
    }

    let html = render_with_effects(Host);
    assert!(html.contains("data-us-val=\"Some(123.5)\""), "US alias lookup failed: {html}");
    assert!(html.contains("data-uk-val=\"Some(77.25)\""), "UK alias lookup failed: {html}");
    assert!(
        html.contains("data-req-renderer=\"canvas\""),
        "dynamic Svg -> Canvas switch failed: {html}"
    );
}
