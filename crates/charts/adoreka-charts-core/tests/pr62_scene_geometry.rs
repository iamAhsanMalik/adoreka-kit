//! PR #62 regression tests for Cartesian, Candlestick, and Polar scene geometry correctness.

use std::collections::BTreeSet;

use adoreka_charts_core::{
    Candle, CandleStyle, ChartKind, ChartSeries, DataPoint, NumericSeriesRef, Paint, Scale,
    ScaleDomain, SceneConfig, SceneOp, TextKind, ValueFormatter, XScaleKind, YScaleKind,
    build_chart_scene, build_chart_scene_numeric,
};

fn value_label_count(ops: &[SceneOp]) -> usize {
    ops.iter().filter(|op| matches!(op, SceneOp::Text { kind: TextKind::Value, .. })).count()
}

#[test]
fn waterfall_linear_and_time_sort_before_running_totals() {
    let pts =
        |xs: &[(&str, f64)]| xs.iter().map(|&(l, v)| DataPoint::new(l, v)).collect::<Vec<_>>();
    let linear =
        vec![ChartSeries::new("Delta", pts(&[("30", -20.0), ("10", 100.0), ("20", 50.0)]))];
    let scene = build_chart_scene(
        &linear,
        &[],
        &BTreeSet::new(),
        &SceneConfig::new(ChartKind::Waterfall).with_x_scale(XScaleKind::Linear),
    );
    assert_eq!(
        scene.hit_buckets.iter().map(|b| b.label.as_str()).collect::<Vec<_>>(),
        vec!["10", "20", "30"]
    );
    assert_eq!(
        [
            scene.hit_buckets[0].rows[1].raw,
            scene.hit_buckets[1].rows[1].raw,
            scene.hit_buckets[2].rows[1].raw,
        ]
        .map(f64::to_bits),
        [100.0_f64, 150.0, 130.0].map(f64::to_bits)
    );
    let timed = vec![ChartSeries::new(
        "Cash",
        pts(&[("2026-03-01", -15.0), ("2026-01-01", 60.0), ("2026-02-01", 25.0)]),
    )];
    let t_scene = build_chart_scene(
        &timed,
        &[],
        &BTreeSet::new(),
        &SceneConfig::new(ChartKind::Waterfall)
            .with_x_scale(XScaleKind::Time)
            .with_waterfall_totals([2usize]),
    );
    assert_eq!(t_scene.hit_buckets[0].label, "2026-01-01");
    assert_eq!(
        [
            t_scene.hit_buckets[0].rows[1].raw,
            t_scene.hit_buckets[1].rows[1].raw,
            t_scene.hit_buckets[2].rows[0].raw,
        ]
        .map(f64::to_bits),
        [60.0_f64, 85.0, 85.0].map(f64::to_bits)
    );
}

#[test]
fn multi_series_numeric_preserves_each_series_x_column() {
    let x0 = [0.0, 2.0, 4.0];
    let y0 = [10.0, 20.0, 30.0];
    let x1 = [1.0, 2.0, 5.0];
    let y1 = [15.0, 25.0, 35.0];
    let s0 = NumericSeriesRef::try_new("A", &x0, &y0).unwrap();
    let s1 = NumericSeriesRef::try_new("B", &x1, &y1).unwrap();
    let cfg = SceneConfig::new(ChartKind::Line).with_x_scale(XScaleKind::Linear);
    let scene = build_chart_scene_numeric(&[s0, s1], &BTreeSet::new(), &cfg);

    assert_eq!(
        scene.hit_buckets.iter().map(|b| b.label.as_str()).collect::<Vec<_>>(),
        vec!["0", "1", "2", "4", "5"]
    );
    let a_vals: Vec<f64> = scene.hit_buckets.iter().map(|b| b.rows[0].raw).collect();
    let b_vals: Vec<f64> = scene.hit_buckets.iter().map(|b| b.rows[1].raw).collect();
    assert_eq!((a_vals[0], a_vals[2], a_vals[3]), (10.0, 20.0, 30.0));
    assert!(a_vals[1].is_nan() && a_vals[4].is_nan());
    assert_eq!((b_vals[1], b_vals[2], b_vals[4]), (15.0, 25.0, 35.0));
    assert!(b_vals[0].is_nan() && b_vals[3].is_nan());
}

#[test]
fn cartesian_label_at_uses_longest_visible_series() {
    let series = vec![
        ChartSeries::new("Short", vec![DataPoint::new("Q1", 10.0), DataPoint::new("Q2", 20.0)]),
        ChartSeries::new(
            "Long",
            vec![
                DataPoint::new("Q1", 12.0),
                DataPoint::new("Q2", 24.0),
                DataPoint::new("Q3", 36.0),
                DataPoint::new("Q4", 48.0),
            ],
        ),
    ];
    let scene =
        build_chart_scene(&series, &[], &BTreeSet::new(), &SceneConfig::new(ChartKind::Line));
    let labels: Vec<&str> = scene.hit_buckets.iter().map(|b| b.label.as_str()).collect();
    assert_eq!(labels, vec!["Q1", "Q2", "Q3", "Q4"]);
}

#[test]
fn zoomed_candlestick_clips_marks_and_overlays_to_price_pane() {
    let candles = vec![
        Candle::new("D1", 100.0, 120.0, 40.0, 95.0),
        Candle::new("D2", 95.0, 160.0, 80.0, 155.0),
        Candle::new("D3", 155.0, 158.0, 140.0, 145.0),
    ];
    let overlays = vec![ChartSeries::new(
        "SMA",
        vec![DataPoint::new("D1", 50.0), DataPoint::new("D2", 110.0), DataPoint::new("D3", 150.0)],
    )];
    let cfg = SceneConfig::new(ChartKind::Candlestick)
        .with_size(600.0, 320.0)
        .with_candle_volumes(vec![1000.0, 2000.0, 1500.0])
        .with_y_domain(ScaleDomain::fixed(90.0, 130.0));
    let scene = build_chart_scene(&overlays, &candles, &BTreeSet::new(), &cfg);

    let div_y = scene
        .ops
        .iter()
        .find_map(|op| match op {
            SceneOp::Line { stroke: Paint::Grid, y1, y2, .. } if (y1 - y2).abs() < 1e-6 => {
                Some(*y1)
            }
            _ => None,
        })
        .expect("volume divider line");
    for s in [
        &scene,
        &build_chart_scene(
            &[],
            &candles,
            &BTreeSet::new(),
            &cfg.with_candle_style(CandleStyle::OhlcBar),
        ),
    ] {
        for op in &s.ops {
            if let SceneOp::Line { stroke: Paint::CandleUp | Paint::CandleDown, y1, y2, .. } = op {
                assert!(*y1 <= div_y && *y2 <= div_y && *y1 >= s.plot_box.y);
            }
        }
    }
    let svg = scene.to_svg_string();
    assert!(!svg.contains("NaN") && !svg.contains("inf"));
}

#[test]
fn partial_nan_candlestick_is_skipped_without_fabricating_ohlc() {
    let candles = vec![
        Candle::new("Good", 100.0, 110.0, 95.0, 105.0),
        Candle::new("Partial1", 100.0, f64::NAN, 90.0, 102.0),
        Candle::new("Partial2", f64::NAN, 120.0, 95.0, f64::NAN),
    ];
    let scene = build_chart_scene(
        &[],
        &candles,
        &BTreeSet::new(),
        &SceneConfig::new(ChartKind::Candlestick).with_show_labels(true),
    );
    assert_eq!(scene.hit_buckets.len(), 3);
    assert_eq!(scene.hit_buckets[0].primary_value, Some(105.0));
    assert!(scene.hit_buckets[1].primary_value.is_none());
    assert!(scene.hit_buckets[2].primary_value.is_none());
    assert!(scene.hit_buckets[1].rows.iter().all(|r| r.raw.is_nan()));
    assert!(scene.hit_buckets[2].rows.iter().all(|r| r.raw.is_nan()));

    let wicks = scene
        .ops
        .iter()
        .filter(|op| {
            matches!(op, SceneOp::Line { stroke: Paint::CandleUp | Paint::CandleDown, .. })
        })
        .count();
    assert_eq!(wicks, 1, "only complete candle should render a wick");
}

#[test]
fn dense_bar_charts_cap_automatic_value_labels() {
    let pts: Vec<DataPoint> =
        (0..40).map(|i| DataPoint::new(format!("P{i}"), f64::from(i + 1))).collect();
    let series = vec![ChartSeries::new("S1", pts)];

    for kind in [
        ChartKind::Bar,
        ChartKind::StackedBar,
        ChartKind::DivergingBar,
        ChartKind::HorizontalBar,
        ChartKind::Waterfall,
    ] {
        let dense = build_chart_scene(
            &series,
            &[],
            &BTreeSet::new(),
            &SceneConfig::new(kind).with_show_labels(true),
        );
        assert_eq!(value_label_count(&dense.ops), 0, "{kind:?} should cap dense labels");
    }

    let mk = |name, off| {
        ChartSeries::new(
            name,
            (0..20).map(|i| DataPoint::new(format!("P{i}"), f64::from(i + off))).collect(),
        )
    };
    let grouped = vec![mk("A", 1), mk("B", 2), mk("C", 3)];
    let dense_grouped = build_chart_scene(
        &grouped,
        &[],
        &BTreeSet::new(),
        &SceneConfig::new(ChartKind::Bar).with_show_labels(true),
    );
    assert_eq!(value_label_count(&dense_grouped.ops), 0);
}

#[test]
fn polar_charts_honor_show_labels_and_y_domain() {
    let series = vec![ChartSeries::new(
        "Metrics",
        vec![
            DataPoint::new("A", 25.0),
            DataPoint::new("B", 50.0),
            DataPoint::new("C", 25.0),
            DataPoint::new("D", 50.0),
        ],
    )];
    for kind in [ChartKind::Pie, ChartKind::Donut, ChartKind::Radar, ChartKind::RadialBar] {
        let on = build_chart_scene(
            &series,
            &[],
            &BTreeSet::new(),
            &SceneConfig::new(kind).with_show_labels(true),
        );
        let off = build_chart_scene(
            &series,
            &[],
            &BTreeSet::new(),
            &SceneConfig::new(kind).with_show_labels(false),
        );
        assert!(value_label_count(&on.ops) > 0, "{kind:?}");
        assert_eq!(value_label_count(&off.ops), 0, "{kind:?}");
    }
    let rb = build_chart_scene(
        &series,
        &[],
        &BTreeSet::new(),
        &SceneConfig::new(ChartKind::RadialBar)
            .with_radial_semi(true)
            .with_y_domain(ScaleDomain::fixed(0.0, 100.0)),
    );
    let sweep = rb.hit_buckets[1].end_deg.unwrap() - rb.hit_buckets[1].start_deg.unwrap();
    assert!((sweep - 90.0).abs() < 1e-6, "got {sweep}");
    let r_cfg = SceneConfig::new(ChartKind::Radar).with_show_grid(false).with_show_axes(false);
    let r_auto = build_chart_scene(&series, &[], &BTreeSet::new(), &r_cfg);
    let r_fixed = build_chart_scene(
        &series,
        &[],
        &BTreeSet::new(),
        &r_cfg.with_y_domain(ScaleDomain::fixed(0.0, 100.0)),
    );
    assert_ne!(r_auto.ops, r_fixed.ops);
}

#[test]
fn x_axis_title_sits_cleanly_below_tick_labels() {
    let series = vec![ChartSeries::new(
        "Rev",
        vec![DataPoint::new("Q1", 10.0), DataPoint::new("Q2", 20.0), DataPoint::new("Q3", 30.0)],
    )];
    let candles =
        vec![Candle::new("D1", 10.0, 12.0, 9.0, 11.0), Candle::new("D2", 11.0, 14.0, 10.0, 13.0)];
    for kind in [ChartKind::Line, ChartKind::HorizontalBar, ChartKind::Candlestick] {
        let cfg = SceneConfig::new(kind).with_size(560.0, 260.0).with_x_axis_title("Period");
        let sc = build_chart_scene(&series, &candles, &BTreeSet::new(), &cfg);
        let title_y = sc
            .ops
            .iter()
            .find_map(|op| match op {
                SceneOp::Text { text, y, kind: TextKind::Axis, .. } if text == "Period" => Some(*y),
                _ => None,
            })
            .expect("x-axis title");
        let tick_y = sc
            .ops
            .iter()
            .filter_map(|op| match op {
                SceneOp::Text { text, y, kind: TextKind::Axis, .. }
                    if text != "Period" && *y > sc.plot_box.y + sc.plot_box.h =>
                {
                    Some(*y)
                }
                _ => None,
            })
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(title_y - tick_y >= 16.0, "{kind:?}: {tick_y} vs {title_y}");
    }
}

#[test]
fn scientific_sub_picoscale_and_extreme_values_stay_valid() {
    let tiny = vec![ChartSeries::new(
        "Trace",
        vec![
            DataPoint::new("0.0", 1e-15),
            DataPoint::new("1e-15", 5e-15),
            DataPoint::new("2e-15", 2e-15),
        ],
    )];
    for kind in [ChartKind::Line, ChartKind::Bar, ChartKind::StackedBar, ChartKind::Waterfall] {
        let cfg = SceneConfig::new(kind)
            .with_x_scale(XScaleKind::Linear)
            .with_y_formatter(Some(ValueFormatter::new(|v| format!("{v:.1e}"))));
        let scene = build_chart_scene(&tiny, &[], &BTreeSet::new(), &cfg);
        if let Some(Scale::Linear { domain_max, .. }) = scene.y_scale {
            assert!(domain_max < 1e-12, "{kind:?} inflated domain_max to {domain_max}");
        }
        let svg = scene.to_svg_string();
        assert!(!svg.contains("NaN") && !svg.contains("inf"), "{kind:?}: {svg}");
    }

    let huge = vec![
        ChartSeries::new("H1", vec![DataPoint::new("A", -1e308), DataPoint::new("B", 1e308)]),
        ChartSeries::new("H2", vec![DataPoint::new("A", 1e308), DataPoint::new("B", 1e308)]),
    ];
    for kind in [ChartKind::Line, ChartKind::Bar, ChartKind::StackedBar, ChartKind::HorizontalBar] {
        let svg = build_chart_scene(&huge, &[], &BTreeSet::new(), &SceneConfig::new(kind))
            .to_svg_string();
        assert!(!svg.contains("NaN") && !svg.contains("inf"), "{kind:?} overflowed: {svg}");
    }
    let tiny_log =
        vec![ChartSeries::new("Ion", vec![DataPoint::new("A", 1e-15), DataPoint::new("B", 1e-12)])];
    let log_sc = build_chart_scene(
        &tiny_log,
        &[],
        &BTreeSet::new(),
        &SceneConfig::new(ChartKind::Line).with_y_scale(YScaleKind::log10()),
    );
    if let Some(Scale::Log { domain_min, domain_max, .. }) = log_sc.y_scale {
        assert!(domain_min <= 1e-14 && domain_max >= 1e-12);
    }
    assert!(!log_sc.to_svg_string().contains("NaN"));
}
