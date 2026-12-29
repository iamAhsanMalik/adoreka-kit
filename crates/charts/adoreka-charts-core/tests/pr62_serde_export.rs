//! Regression tests for Scene IR serde, `±1e308` overflow guards, standalone offline SVG
//! export, and RFC-4180 CSV header handling.

use std::collections::BTreeSet;
use std::sync::Arc;

use adoreka_charts_core::{
    ChartKind, ChartSeries, DataPoint, HitBucket, HitMode, LinearGradientDef, Paint, PlotBox,
    SceneConfig, SceneIr, SceneOp, SceneStats, SeriesKind, TextAlign, TextKind, TooltipRow,
    ValueFormatter, YAxisSide, build_chart_scene, to_csv_string, to_svg_string,
    to_svg_string_with_prefix,
};

fn row(name: &str, raw: f64) -> TooltipRow {
    TooltipRow {
        name: Arc::from(name),
        color: Arc::from("#6366f1"),
        raw,
        value: None,
        px: None,
        py: None,
        y_axis: YAxisSide::Left,
    }
}

fn bucket(
    index: usize,
    label: &str,
    primary_value: Option<f64>,
    rows: Vec<TooltipRow>,
) -> HitBucket {
    HitBucket {
        index,
        label: label.to_string(),
        x: None,
        y: None,
        in_r: None,
        out_r: None,
        start_deg: None,
        end_deg: None,
        primary_value,
        rows,
    }
}

fn manual_scene(hit_mode: HitMode, hit_buckets: Vec<HitBucket>) -> SceneIr {
    SceneIr {
        width: 400.0,
        height: 200.0,
        plot_box: PlotBox { x: 40.0, y: 20.0, w: 320.0, h: 150.0 },
        ops: Vec::new(),
        gradients: Vec::new(),
        hit_buckets,
        hit_mode,
        stats: SceneStats::default(),
        formatter: None,
        y2_formatter: None,
        x_scale: None,
        y_scale: None,
        y2_scale: None,
        clip_marks: false,
        warnings: Vec::new(),
    }
}

#[cfg(feature = "serde")]
#[test]
fn scene_config_serde_round_trip_partial_and_non_finite_volumes() {
    let cfg = SceneConfig::new(ChartKind::Candlestick)
        .with_size(800.0, 420.0)
        .with_y_formatter(ValueFormatter::prefix("$"))
        .with_candle_volumes(vec![100.0, f64::NAN, f64::INFINITY, 250.0]);

    let json = serde_json::to_string(&cfg).expect("serialize SceneConfig");
    assert!(json.contains("[100.0,null,null,250.0]"));

    let restored: SceneConfig = serde_json::from_str(&json).expect("deserialize SceneConfig");
    assert_eq!(restored.kind, ChartKind::Candlestick);
    assert_eq!(restored.width.to_bits(), 800.0_f64.to_bits());
    assert_eq!(restored.height.to_bits(), 420.0_f64.to_bits());
    assert!(restored.y_formatter.is_none());
    assert_eq!(restored.candle_volumes.len(), 4);
    assert_eq!(restored.candle_volumes[0].to_bits(), 100.0_f64.to_bits());
    assert!(restored.candle_volumes[1].is_nan());
    assert!(restored.candle_volumes[2].is_nan());
    assert_eq!(restored.candle_volumes[3].to_bits(), 250.0_f64.to_bits());

    let partial: SceneConfig =
        serde_json::from_str(r#"{"kind":"Bar","width":640.0}"#).expect("partial SceneConfig");
    assert_eq!(partial.kind, ChartKind::Bar);
    assert_eq!(partial.width.to_bits(), 640.0_f64.to_bits());
    assert_eq!(partial.height.to_bits(), SceneConfig::default().height.to_bits());
}

#[cfg(all(feature = "serde", feature = "cartesian"))]
#[test]
fn scene_ir_serde_round_trips_with_non_finite_rows_and_primary_value() {
    let series = vec![ChartSeries::new(
        "Revenue",
        vec![
            DataPoint::new("Q1", 10.0),
            DataPoint::new("Q2", f64::NAN),
            DataPoint::new("Q3", 30.0),
        ],
    )];
    let cfg = SceneConfig::new(ChartKind::Area)
        .with_y_formatter(ValueFormatter::fixed(2))
        .with_size(500.0, 220.0);
    let mut scene = build_chart_scene(&series, &[], &BTreeSet::new(), &cfg);
    scene.hit_buckets[0].rows.push(row("InfRow", f64::INFINITY));
    scene.hit_buckets[0].rows.push(row("NegInfRow", f64::NEG_INFINITY));
    scene.hit_buckets[0].primary_value = Some(f64::NAN);
    scene.hit_buckets[2].primary_value = Some(f64::INFINITY);

    let json = serde_json::to_string(&scene).expect("serialize SceneIr");
    let v: serde_json::Value = serde_json::from_str(&json).expect("parse SceneIr json");
    assert!(v["hit_buckets"][0]["primary_value"].is_null());
    assert!(v["hit_buckets"][2]["primary_value"].is_null());
    assert!(v["hit_buckets"][0]["rows"][1]["raw"].is_null());
    assert!(v["hit_buckets"][0]["rows"][2]["raw"].is_null());

    let restored: SceneIr = serde_json::from_str(&json).expect("deserialize SceneIr");
    assert_eq!(restored.width.to_bits(), 500.0_f64.to_bits());
    assert!(restored.formatter.is_none());
    assert!(restored.hit_buckets[0].primary_value.is_none());
    assert!(restored.hit_buckets[2].primary_value.is_none());
    assert!(restored.hit_buckets[0].rows[1].raw.is_nan());
    assert!(restored.hit_buckets[0].rows[2].raw.is_nan());
    assert!(restored.stats.bucket_totals[1].is_nan());
    assert_eq!(restored.hit_buckets[2].rows[0].raw.to_bits(), 30.0_f64.to_bits());
}

#[cfg(feature = "cartesian")]
#[test]
fn finalize_stats_guards_extreme_1e308_overflow() {
    let cancelling =
        vec![ChartSeries::new("S", vec![DataPoint::new("A", 1e308), DataPoint::new("B", -1e308)])];
    let sc =
        build_chart_scene(&cancelling, &[], &BTreeSet::new(), &SceneConfig::new(ChartKind::Bar));
    assert!(sc.stats.sum_abs.is_finite());
    assert!(sc.stats.sum_signed.is_finite());
    assert_eq!(sc.stats.sum_signed.to_bits(), 0.0_f64.to_bits());

    let triple = vec![ChartSeries::new(
        "S",
        vec![DataPoint::new("A", 1e308), DataPoint::new("B", 1e308), DataPoint::new("C", -1e308)],
    )];
    let sc3 = build_chart_scene(&triple, &[], &BTreeSet::new(), &SceneConfig::new(ChartKind::Bar));
    assert!(sc3.stats.sum_abs.is_finite());
    assert!(sc3.stats.sum_signed.is_finite());
    assert!((sc3.stats.sum_signed - 1e308).abs() < 1e293);

    let same_sign =
        vec![ChartSeries::new("S", vec![DataPoint::new("A", 1e308), DataPoint::new("B", 1e308)])];
    let sc2 =
        build_chart_scene(&same_sign, &[], &BTreeSet::new(), &SceneConfig::new(ChartKind::Bar));
    assert!(sc2.stats.sum_abs.is_finite());
    assert!(sc2.stats.sum_signed.is_finite());
    assert_eq!(sc2.stats.sum_abs.to_bits(), f64::MAX.to_bits());
    assert_eq!(sc2.stats.sum_signed.to_bits(), f64::MAX.to_bits());
}

#[cfg(feature = "cartesian")]
#[test]
fn svg_export_is_standalone_offline_with_font_and_no_double_prefix() {
    let series = vec![
        ChartSeries::new("Area", vec![DataPoint::new("Jan", 10.0), DataPoint::new("Feb", 40.0)])
            .with_kind(SeriesKind::Area),
        ChartSeries::new("Bar", vec![DataPoint::new("Jan", 20.0), DataPoint::new("Feb", 30.0)])
            .with_kind(SeriesKind::Bar),
    ];
    let cfg = SceneConfig::new(ChartKind::Area).with_show_axes(true).with_show_grid(true);
    let scene = build_chart_scene(&series, &[], &BTreeSet::new(), &cfg);

    let svg = to_svg_string(&scene);
    assert!(svg.contains("font-family="), "root SVG must emit font-family: {svg}");
    assert!(!svg.contains("var(--"), "standalone SVG must resolve CSS vars: {svg}");
    assert!(!svg.contains("currentColor"), "standalone SVG must resolve currentColor: {svg}");
    assert!(!svg.contains("dx-dx-grad-"), "gradient ID must not double-prefix: {svg}");
    assert!(svg.contains("<linearGradient id=\"dx-grad-"), "expected dx-grad- ID: {svg}");
    assert!(svg.contains("url(#dx-grad-"), "expected matching url(#dx-grad-): {svg}");

    let prefixed = to_svg_string_with_prefix(&scene, "chart-a");
    assert!(prefixed.contains("<linearGradient id=\"chart-a-grad-"));
    assert!(prefixed.contains("url(#chart-a-grad-"));
    assert!(!prefixed.contains("chart-a-dx-grad-"));

    // Live DOM Paint::as_svg() keeps dynamic CSS variables intact.
    assert!(Paint::Grid.as_svg().contains("var(--dx-chart-grid"));
    assert!(!Paint::Grid.as_standalone_svg().contains("var(--"));
}

#[test]
fn svg_export_resolves_custom_var_and_current_color_paints() {
    let mut scene = manual_scene(HitMode::CartesianX, Vec::new());
    scene.gradients.push(LinearGradientDef {
        id: "dx-grad-custom-0".to_string(),
        color: "var(--dx-chart-accent, #22c55e)".to_string(),
        top_opacity: 0.4,
        bot_opacity: 0.0,
    });
    scene.ops = vec![
        SceneOp::Path {
            d: "M0 0 L10 10".to_string(),
            fill: Paint::gradient("dx-grad-custom-0"),
            fill_opacity: 1.0,
            stroke: Paint::color("var(--dx-chart-line, #38bdf8)"),
            stroke_width: 2.0,
        },
        SceneOp::Circle {
            cx: 5.0,
            cy: 5.0,
            r: 3.0,
            fill: Paint::color("currentColor"),
            fill_opacity: 1.0,
            stroke: Paint::Surface,
            stroke_width: 1.0,
        },
        SceneOp::Text {
            x: 10.0,
            y: 10.0,
            text: "Hi".to_string(),
            align: TextAlign::Start,
            kind: TextKind::Axis,
        },
    ];
    let svg = to_svg_string(&scene);
    assert!(!svg.contains("var(--"));
    assert!(!svg.contains("currentColor"));
    assert!(svg.contains("stop-color=\"#22c55e\""));
    assert!(svg.contains("stroke=\"#38bdf8\""));
    assert!(svg.contains("stroke=\"#09090b\""));
    assert!(svg.contains("id=\"dx-grad-custom-0\""));
    assert!(svg.contains("url(#dx-grad-custom-0)"));
}

#[test]
fn csv_disambiguates_duplicate_series_headers_without_dropping_values() {
    let scene = manual_scene(
        HitMode::CartesianX,
        vec![
            bucket(
                0,
                "Q1",
                None,
                vec![row("Revenue", 10.0), row("Revenue (2)", 99.0), row("Revenue", 20.0)],
            ),
            bucket(
                1,
                "Q2",
                None,
                vec![row("Revenue", 30.0), row("Revenue (2)", 88.0), row("Revenue", 40.0)],
            ),
        ],
    );
    let csv = to_csv_string(&scene);
    assert_eq!(csv, "Category,Revenue,Revenue (2),Revenue (3)\nQ1,10,99,20\nQ2,30,88,40\n");
}

#[test]
fn csv_single_slice_pie_and_sparse_single_series_headers() {
    let same_name_slice = manual_scene(
        HitMode::PolarSlice,
        vec![bucket(0, "Only", Some(100.0), vec![row("Only", 100.0)])],
    );
    assert_eq!(to_csv_string(&same_name_slice), "Category,Value\nOnly,100\n");

    let sparse_cartesian = manual_scene(
        HitMode::CartesianX,
        vec![bucket(0, "Q1", None, vec![row("Sales", 10.0)]), bucket(1, "Q2", None, Vec::new())],
    );
    assert_eq!(to_csv_string(&sparse_cartesian), "Category,Sales\nQ1,10\nQ2,\n");
}

#[cfg(feature = "polar")]
#[test]
fn csv_compiled_single_slice_pie_keeps_distinct_series_name() {
    let series = vec![ChartSeries::new("Share", vec![DataPoint::new("Only", 100.0)])];
    let scene =
        build_chart_scene(&series, &[], &BTreeSet::new(), &SceneConfig::new(ChartKind::Pie));
    assert_eq!(to_csv_string(&scene), "Category,Share\nOnly,100\n");
}
