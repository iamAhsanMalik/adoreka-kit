//! PR #38 tests for composed charts, X-axis reference overlays, and axis titles.

use std::collections::BTreeSet;

use adoreka_charts_core::{
    ChartKind, ChartSeries, DataPoint, ReferenceAxis, ReferenceBand, ReferenceLine, Scale,
    SceneConfig, SceneOp, SeriesKind, TextAlign, TextKind, YAxisSide, YScaleKind,
    build_chart_scene,
};

#[test]
fn composed_line_with_bar_zero_anchors_and_emits_value_labels() {
    let series = vec![
        ChartSeries::new(
            "Net Delta",
            vec![
                DataPoint::new("Q1", 40.0),
                DataPoint::new("Q2", 65.0),
                DataPoint::new("Q3", 80.0),
            ],
        )
        .with_kind(SeriesKind::Bar),
        ChartSeries::new(
            "Target",
            vec![
                DataPoint::new("Q1", 50.0),
                DataPoint::new("Q2", 55.0),
                DataPoint::new("Q3", 70.0),
            ],
        )
        .with_kind(SeriesKind::Area),
    ];
    let cfg = SceneConfig::new(ChartKind::Line).with_size(640.0, 280.0).with_show_labels(true);
    let scene = build_chart_scene(&series, &[], &BTreeSet::new(), &cfg);

    if let Some(Scale::Linear { domain_min, .. }) = scene.y_scale {
        assert!(domain_min <= 0.0, "expected composed bar y_min <= 0.0, got {domain_min}");
    } else {
        panic!("expected linear y_scale");
    }

    let value_labels: Vec<&str> = scene
        .ops
        .iter()
        .filter_map(|op| match op {
            SceneOp::Text { text, kind: TextKind::Value, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(value_labels.contains(&"40"));
    assert!(value_labels.contains(&"65"));
    assert!(value_labels.contains(&"80"));
}

#[test]
fn composed_negative_bar_and_log_y_render_finite_svg() {
    let neg_series = vec![
        ChartSeries::new(
            "Variance",
            vec![
                DataPoint::new("Jan", -25.0),
                DataPoint::new("Feb", 30.0),
                DataPoint::new("Mar", -10.0),
            ],
        )
        .with_kind(SeriesKind::Bar),
    ];
    let neg_scene = build_chart_scene(
        &neg_series,
        &[],
        &BTreeSet::new(),
        &SceneConfig::new(ChartKind::Line).with_size(500.0, 260.0),
    );
    let neg_svg = neg_scene.to_svg_string();
    assert!(!neg_svg.contains("NaN"));
    assert!(!neg_svg.contains("inf"));

    let log_series = vec![
        ChartSeries::new(
            "Traffic",
            vec![
                DataPoint::new("A", 10.0),
                DataPoint::new("B", 100.0),
                DataPoint::new("C", 1_000.0),
            ],
        )
        .with_kind(SeriesKind::Bar),
    ];
    let log_scene = build_chart_scene(
        &log_series,
        &[],
        &BTreeSet::new(),
        &SceneConfig::new(ChartKind::Line)
            .with_size(500.0, 260.0)
            .with_y_scale(YScaleKind::log10()),
    );
    assert!(matches!(log_scene.y_scale, Some(Scale::Log { .. })));
    assert!(!log_scene.to_svg_string().contains("NaN"));
}

#[test]
fn x_axis_reference_line_band_and_axis_titles_render() {
    let series = vec![
        ChartSeries::new(
            "Rev",
            vec![DataPoint::new("0", 10.0), DataPoint::new("5", 45.0), DataPoint::new("10", 80.0)],
        ),
        ChartSeries::new(
            "Margin",
            vec![DataPoint::new("0", 15.0), DataPoint::new("5", 22.0), DataPoint::new("10", 29.0)],
        )
        .with_y_axis(YAxisSide::Right),
    ];
    let x_line = ReferenceLine::new(5.0).on_x_axis().with_label("Launch");
    let x_band = ReferenceBand::new(2.0, 7.0).on_x_axis().with_label("Beta Window");
    assert_eq!(x_line.axis, ReferenceAxis::X);
    assert_eq!(x_band.axis, ReferenceAxis::X);

    let cfg = SceneConfig::new(ChartKind::Line)
        .with_size(640.0, 300.0)
        .with_x_scale(adoreka_charts_core::XScaleKind::Linear)
        .with_reference_lines(vec![x_line])
        .with_reference_bands(vec![x_band])
        .with_x_axis_title("Sprint")
        .with_y_axis_title("Revenue ($k)")
        .with_y2_axis_title("Margin (%)");
    let scene = build_chart_scene(&series, &[], &BTreeSet::new(), &cfg);

    let vertical_line = scene
        .ops
        .iter()
        .any(|op| matches!(op, SceneOp::Line { x1, x2, y1, y2, .. } if (x1 - x2).abs() < 1e-6 && (y2 - y1) > 40.0));
    assert!(vertical_line, "expected vertical X-axis reference line");

    let axis_texts: Vec<(&str, TextAlign)> = scene
        .ops
        .iter()
        .filter_map(|op| match op {
            SceneOp::Text { text, align, kind: TextKind::Axis, .. } => {
                Some((text.as_str(), *align))
            }
            _ => None,
        })
        .collect();
    assert!(axis_texts.contains(&("Launch", TextAlign::Start)));
    assert!(axis_texts.contains(&("Beta Window", TextAlign::Middle)));
    assert!(axis_texts.contains(&("Sprint", TextAlign::Middle)));
    assert!(axis_texts.contains(&("Revenue ($k)", TextAlign::Start)));
    assert!(axis_texts.contains(&("Margin (%)", TextAlign::End)));
}
