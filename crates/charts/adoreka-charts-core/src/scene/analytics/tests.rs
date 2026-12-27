//! Unit tests for hit-testing, peak callouts, and 2D scatter hit-testing.

use std::sync::Arc;

use super::*;
use crate::scene::ir::{PlotBox, SceneStats, TooltipRow};

fn make_row(name: &str, raw: f64, py: Option<f64>) -> TooltipRow {
    TooltipRow {
        name: Arc::from(name),
        color: Arc::from("#6366f1"),
        raw,
        value: None,
        px: None,
        py,
        y_axis: crate::data::YAxisSide::Left,
    }
}

#[test]
fn peak_callout_skips_all_nan_buckets_even_with_negative_values() {
    let scene = SceneIr {
        width: 400.0,
        height: 200.0,
        plot_box: PlotBox { x: 40.0, y: 20.0, w: 320.0, h: 150.0 },
        ops: Vec::new(),
        gradients: Vec::new(),
        hit_buckets: vec![
            HitBucket {
                index: 0,
                label: "NaN".into(),
                x: Some(80.0),
                y: None,
                in_r: None,
                out_r: None,
                start_deg: None,
                end_deg: None,
                primary_value: None,
                rows: vec![make_row("s", f64::NAN, None)],
            },
            HitBucket {
                index: 1,
                label: "Neg".into(),
                x: Some(200.0),
                y: None,
                in_r: None,
                out_r: None,
                start_deg: None,
                end_deg: None,
                primary_value: None,
                rows: vec![make_row("s", -12.0, Some(100.0))],
            },
        ],
        hit_mode: HitMode::CartesianX,
        stats: SceneStats::default(),
        formatter: None,
        y2_formatter: None,
        x_scale: None,
        y_scale: None,
        y2_scale: None,
        clip_marks: false,
        warnings: Vec::new(),
    }
    .finalize_stats();

    let callout = compute_peak_callout(&scene).expect("should select Neg");
    assert!(callout.text.contains("Neg"), "got {}", callout.text);
    assert!(scene.stats.bucket_totals[0].is_nan());
    assert_eq!(scene.stats.sorted_desc_totals, vec![-12.0]);
}

#[test]
fn polar_ring_hit_test_respects_center_and_semi_circle_empty_half() {
    let scene = SceneIr {
        width: 300.0,
        height: 200.0,
        plot_box: PlotBox { x: 50.0, y: 20.0, w: 200.0, h: 200.0 },
        ops: Vec::new(),
        gradients: Vec::new(),
        hit_buckets: vec![HitBucket {
            index: 0,
            label: "CPU".into(),
            x: None,
            y: None,
            in_r: Some(40.0),
            out_r: Some(80.0),
            start_deg: Some(270.0),
            end_deg: Some(450.0),
            primary_value: None,
            rows: vec![make_row("CPU", 75.0, None)],
        }],
        hit_mode: HitMode::PolarRing,
        stats: SceneStats::default(),
        formatter: None,
        y2_formatter: None,
        x_scale: None,
        y_scale: None,
        y2_scale: None,
        clip_marks: false,
        warnings: Vec::new(),
    }
    .finalize_stats();

    assert_eq!(hit_test_scene_index(&scene, 150.0, 60.0), Some(0));
    assert_eq!(hit_test_scene_index(&scene, 150.0, 180.0), None);
}

#[test]
fn unstacked_multi_series_peak_reports_max_series_not_sum_while_stacked_sums() {
    use crate::data::{ChartKind, ChartSeries, DataPoint};
    use crate::scene::{SceneConfig, build_chart_scene};
    use std::collections::BTreeSet;

    let series = vec![
        ChartSeries::new("Profit", vec![DataPoint::new("KL", 450.0), DataPoint::new("JB", 210.0)])
            .with_color("#10b981"),
        ChartSeries::new("Sales", vec![DataPoint::new("KL", 1200.0), DataPoint::new("JB", 760.0)])
            .with_color("#6366f1"),
    ];

    for kind in [ChartKind::Area, ChartKind::Bar, ChartKind::Line] {
        let scene = build_chart_scene(&series, &[], &BTreeSet::new(), &SceneConfig::new(kind));
        let peak = compute_peak_callout(&scene).expect("unstacked peak callout");
        assert!(
            peak.text.contains("1.2k") || peak.text.contains("1200"),
            "{kind:?} peak should report max single series (1200), got {}",
            peak.text
        );
        assert!(
            !peak.text.contains("1.6k") && !peak.text.contains("1650"),
            "{kind:?} peak must not sum independent series, got {}",
            peak.text
        );
        assert_eq!(peak.color, "#6366f1", "{kind:?} peak color should match tallest series");
        assert!(
            peak.ex <= peak.tx + 1e-6
                || peak.ex >= peak.tx + peak.box_w - 1e-6
                || (peak.ey <= peak.ty + 1e-6 || peak.ey >= peak.ty + 22.0 - 1e-6),
            "leader endpoint ({}, {}) crossed inside box ({}, {}, w={})",
            peak.ex,
            peak.ey,
            peak.tx,
            peak.ty,
            peak.box_w
        );
    }

    let stacked =
        build_chart_scene(&series, &[], &BTreeSet::new(), &SceneConfig::new(ChartKind::StackedBar));
    let stacked_peak = compute_peak_callout(&stacked).expect("stacked peak callout");
    assert!(
        stacked_peak.text.contains("1.6k")
            || stacked_peak.text.contains("1.7k")
            || stacked_peak.text.contains("1650"),
        "StackedBar peak should report stacked sum (1650), got {}",
        stacked_peak.text
    );
}

#[test]
fn scatter_2d_hit_test_selects_nearest_point_on_stacked_x() {
    let mk_bucket = |index: usize, x: f64, y: f64| HitBucket {
        index,
        label: format!("p{index}"),
        x: Some(x),
        y: Some(y),
        in_r: None,
        out_r: None,
        start_deg: None,
        end_deg: None,
        primary_value: Some(y),
        rows: vec![TooltipRow {
            name: std::sync::Arc::from("S"),
            color: std::sync::Arc::from("#6366f1"),
            raw: y,
            value: None,
            px: Some(x),
            py: Some(y),
            y_axis: crate::data::YAxisSide::Left,
        }],
    };
    let scene = SceneIr {
        width: 200.0,
        height: 120.0,
        plot_box: PlotBox { x: 0.0, y: 0.0, w: 200.0, h: 120.0 },
        ops: Vec::new(),
        gradients: Vec::new(),
        hit_buckets: vec![
            mk_bucket(0, 100.0, 20.0),
            mk_bucket(1, 100.0, 80.0),
            mk_bucket(2, 106.0, 78.0),
        ],
        hit_mode: HitMode::Cartesian2D,
        stats: SceneStats::default(),
        formatter: None,
        y2_formatter: None,
        x_scale: None,
        y_scale: None,
        y2_scale: None,
        clip_marks: false,
        warnings: Vec::new(),
    }
    .finalize_stats();

    assert_eq!(hit_test_scene_index(&scene, 100.0, 22.0), Some(0));
    assert_eq!(hit_test_scene_index(&scene, 100.0, 79.0), Some(1));
    assert_eq!(hit_test_scene_index(&scene, 107.0, 78.0), Some(2));
    assert_eq!(hit_test_scene_index(&scene, 100.0, 140.0), None);
}
