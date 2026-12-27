//! Unit tests for SVG and CSV scene export.

use std::sync::Arc;

use crate::data::YAxisSide;
use crate::scene::ir::{
    HitBucket, HitMode, LinearGradientDef, Paint, PlotBox, SceneIr, SceneOp, SceneStats, TextAlign,
    TextKind, TooltipRow,
};

use super::{to_csv_string, to_svg_string, to_svg_string_with_prefix};

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
fn fixture_scene() -> SceneIr {
    SceneIr {
        width: 400.0,
        height: 200.0,
        plot_box: PlotBox { x: 40.0, y: 20.0, w: 320.0, h: 150.0 },
        gradients: vec![LinearGradientDef {
            id: "area-0".to_string(),
            color: "#6366f1".to_string(),
            top_opacity: 0.35,
            bot_opacity: 0.0,
        }],
        ops: vec![
            SceneOp::Path {
                d: "M40 170 L360 20 L360 170 Z".to_string(),
                fill: Paint::gradient("area-0"),
                fill_opacity: 1.0,
                stroke: Paint::Grid,
                stroke_width: 1.0,
            },
            SceneOp::Path {
                d: String::new(),
                fill: Paint::None,
                fill_opacity: 1.0,
                stroke: Paint::color("#ff0000"),
                stroke_width: 2.0,
            },
            SceneOp::Circle {
                cx: 120.0,
                cy: 80.0,
                r: 4.0,
                fill: Paint::color("#22c55e"),
                fill_opacity: 0.9,
                stroke: Paint::GridStrong,
                stroke_width: 1.5,
            },
            SceneOp::Line {
                x1: f64::NAN,
                y1: 0.0,
                x2: 100.0,
                y2: 100.0,
                stroke: Paint::Grid,
                stroke_width: 1.0,
                dashed: false,
            },
            SceneOp::Text {
                x: 200.0,
                y: 190.0,
                text: "Q2 & Q3 <peak>".to_string(),
                align: TextAlign::Middle,
                kind: TextKind::Axis,
            },
        ],
        hit_buckets: vec![
            HitBucket {
                index: 0,
                label: "Q1".to_string(),
                x: Some(40.0),
                y: None,
                in_r: None,
                out_r: None,
                start_deg: None,
                end_deg: None,
                primary_value: None,
                rows: vec![
                    TooltipRow {
                        name: Arc::from("Revenue, USD"),
                        color: Arc::from("#6366f1"),
                        raw: 120.0,
                        value: None,
                        px: None,
                        py: None,
                        y_axis: YAxisSide::Left,
                    },
                    TooltipRow {
                        name: Arc::from("Costs"),
                        color: Arc::from("#38bdf8"),
                        raw: 80.0,
                        value: None,
                        px: None,
                        py: None,
                        y_axis: YAxisSide::Left,
                    },
                ],
            },
            HitBucket {
                index: 1,
                label: "Q2 & Q3".to_string(),
                x: Some(360.0),
                y: None,
                in_r: None,
                out_r: None,
                start_deg: None,
                end_deg: None,
                primary_value: None,
                rows: vec![
                    TooltipRow {
                        name: Arc::from("Revenue, USD"),
                        color: Arc::from("#6366f1"),
                        raw: 240.0,
                        value: None,
                        px: None,
                        py: None,
                        y_axis: YAxisSide::Left,
                    },
                    TooltipRow {
                        name: Arc::from("Costs"),
                        color: Arc::from("#38bdf8"),
                        raw: f64::NAN,
                        value: None,
                        px: None,
                        py: None,
                        y_axis: YAxisSide::Left,
                    },
                ],
            },
        ],
        hit_mode: HitMode::CartesianX,
        stats: SceneStats::default(),
        formatter: None,
        y2_formatter: None,
        x_scale: None,
        y_scale: None,
        y2_scale: None,
        clip_marks: true,
        warnings: Vec::new(),
    }
    .finalize_stats()
}

#[test]
fn svg_export_prefixes_ids_emits_stroke_opacity_and_escapes_xml() {
    let scene = fixture_scene();

    let default_svg = to_svg_string(&scene);
    assert!(default_svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    assert!(default_svg.ends_with("</svg>"));
    assert!(default_svg.contains("<clipPath id=\"dx-plot-clip\">"));
    assert!(default_svg.contains("<linearGradient id=\"dx-area-0\""));
    assert!(default_svg.contains("fill=\"url(#dx-area-0)\""));
    assert!(default_svg.contains("clip-path=\"url(#dx-plot-clip)\""));
    assert!(default_svg.contains("stroke-opacity=\"0.14\""));
    assert!(default_svg.contains("stroke-opacity=\"0.26\""));
    assert!(default_svg.contains("Q2 &amp; Q3 &lt;peak&gt;"));
    assert!(!default_svg.contains("d=\"\""));
    assert!(!default_svg.contains("NaN"));

    let custom_svg = to_svg_string_with_prefix(&scene, "chartA");
    assert!(custom_svg.contains("<clipPath id=\"chartA-plot-clip\">"));
    assert!(custom_svg.contains("<linearGradient id=\"chartA-area-0\""));
    assert!(custom_svg.contains("fill=\"url(#chartA-area-0)\""));
    assert!(custom_svg.contains("clip-path=\"url(#chartA-plot-clip)\""));
    assert!(!custom_svg.contains("dx-plot-clip"));
}

#[test]
fn csv_export_escapes_rfc4180_and_omits_non_finite() {
    let scene = fixture_scene();
    let csv = to_csv_string(&scene);
    assert_eq!(csv, "Category,\"Revenue, USD\",Costs\nQ1,120,80\nQ2 & Q3,240,\n");
}

#[test]
fn csv_export_neutralizes_formula_injection_while_keeping_negative_numbers() {
    let mut scene = fixture_scene();
    scene.hit_buckets[0].rows[0].name = Arc::from("=HYPERLINK(\"http://x\")");
    scene.hit_buckets.push(HitBucket {
        index: 2,
        label: "=SUM(A1:A2)".to_string(),
        x: None,
        y: None,
        in_r: None,
        out_r: None,
        start_deg: None,
        end_deg: None,
        primary_value: None,
        rows: scene.hit_buckets[0].rows.clone(),
    });
    for lbl in ["+cmd|'/C calc'!A0", "-2+3", "@SUM(1)", "\t=1", " =2", "-42.5", "+10"] {
        let idx = scene.hit_buckets.len();
        scene.hit_buckets.push(HitBucket {
            index: idx,
            label: lbl.to_string(),
            x: None,
            y: None,
            in_r: None,
            out_r: None,
            start_deg: None,
            end_deg: None,
            primary_value: None,
            rows: vec![],
        });
    }
    let csv = to_csv_string(&scene);
    assert!(csv.contains("\"'=HYPERLINK(\"\"http://x\"\")\""));
    assert!(csv.contains("\"'=SUM(A1:A2)\""));
    assert!(csv.contains("\"'+cmd|'/C calc'!A0\""));
    assert!(csv.contains("\"'-2+3\""));
    assert!(csv.contains("\"'@SUM(1)\""));
    assert!(csv.contains("\"'\t=1\""));
    assert!(csv.contains("\"' =2\""));
    assert!(csv.contains("\n-42.5,,,\n"));
    assert!(csv.contains("\n+10,,,\n"));
}
