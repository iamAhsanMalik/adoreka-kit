//! Regression tests for PR #62 (`adoreka-charts-core` math, scales, formatting, analytics & time).

use std::sync::Arc;

use adoreka_charts_core::{
    CurveKind, HitBucket, HitMode, PlotBox, Scale, SceneIr, SceneStats, TooltipRow, ValueFormatter,
    bollinger_bands, build_curve_path, compute_tooltip_analytics, format_compact_number,
    format_timestamp_ms, log_ticks, lttb_downsample_by, parse_timestamp_ms, time_ticks,
};

fn approx(a: f64, b: f64, eps: f64, ctx: &str) {
    assert!((a - b).abs() <= eps, "{ctx}: expected {a} ≈ {b} (diff = {})", (a - b).abs());
}

fn exact_mean_std(window: &[f64]) -> (f64, f64) {
    let base = window[0];
    let n = f64::from(u32::try_from(window.len()).unwrap_or(u32::MAX));
    let mean = base + window.iter().map(|&v| v - base).sum::<f64>() / n;
    let var = window.iter().map(|&v| (v - mean).powi(2)).sum::<f64>() / n;
    (mean, var.sqrt())
}

#[test]
fn bollinger_bands_resists_anchor_drift_and_spike_cancellation() {
    // Regime shift far from initial anchor (100 -> 1e9) with tiny variance.
    let mut series = vec![100.0; 10];
    for k in 0..20 {
        series.push(1e9 + f64::from(k % 3));
    }
    let period = 3;
    let bb = bollinger_bands(&series, period, 2.0);
    for i in 12..series.len() {
        let (m, sd) = exact_mean_std(&series[i + 1 - period..=i]);
        approx(bb.middle[i], m, 1e-4, &format!("drift mid[{i}]"));
        approx(bb.upper[i], m + 2.0 * sd, 1e-3, &format!("drift upper[{i}]"));
        approx(bb.lower[i], m - 2.0 * sd, 1e-3, &format!("drift lower[{i}]"));
    }

    // Large spike entering and leaving window must not corrupt subsequent variance.
    let mut spiked = vec![10.0, 11.0, 12.0, 1e10, 10.0, 11.0, 12.0, 10.0, 11.0, 12.0];
    spiked.extend([10.0, 11.0, 12.0]);
    let bb_s = bollinger_bands(&spiked, 3, 2.0);
    for i in 6..spiked.len() {
        let (m, sd) = exact_mean_std(&spiked[i + 1 - 3..=i]);
        approx(bb_s.middle[i], m, 1e-9, &format!("spike mid[{i}]"));
        approx(bb_s.upper[i], m + 2.0 * sd, 1e-9, &format!("spike upper[{i}]"));
        approx(bb_s.lower[i], m - 2.0 * sd, 1e-9, &format!("spike lower[{i}]"));
    }
    // Extreme-magnitude constant offset stays accurate on middle band.
    let offset = [1e15, 1e15 + 1.0, 1e15 + 2.0];
    let bb_hi = bollinger_bands(&offset, 3, 2.0);
    approx(bb_hi.middle[2], 1e15 + 1.0, 1e-6, "high-offset mid");
    assert!(bb_hi.upper[2] > bb_hi.middle[2]);
    assert!(bb_hi.lower[2] < bb_hi.middle[2]);
}

#[test]
fn isolated_and_gap_isolated_points_emit_visible_segments() {
    for curve in [CurveKind::Linear, CurveKind::Step, CurveKind::Monotone] {
        let single = build_curve_path(&[(10.0, 20.0)], curve);
        assert!(single.contains(" L"), "{curve:?} single point must emit L segment: {single}");
        assert!(!single.contains("NaN"));
    }

    let pts = [(0.0, 10.0), (10.0, f64::NAN), (20.0, 30.0), (30.0, f64::NAN), (40.0, 50.0)];
    let gapped = build_curve_path(&pts, CurveKind::Linear);
    assert_eq!(gapped.matches('M').count(), 3, "three isolated runs: {gapped}");
    assert_eq!(gapped.matches(" L").count(), 3, "every isolated run emits ink: {gapped}");
    assert!(!gapped.contains("NaN"));

    // Huge finite X never yields NaN or Inf.
    let huge = build_curve_path(&[(f64::MAX, 10.0)], CurveKind::Linear);
    assert!(huge.contains(" L"));
    assert!(!huge.contains("NaN") && !huge.contains("inf"));
}

#[test]
fn format_compact_preserves_tiny_scientific_values_and_quarter_steps() {
    assert_eq!(format_compact_number(0.0), "0");
    assert_eq!(format_compact_number(-0.0), "0");
    assert_eq!(format_compact_number(1e-13), "1.00e-13");
    assert_eq!(format_compact_number(-1e-12), "-1.00e-12");
    assert_eq!(format_compact_number(1e-9), "1.00e-9");
    assert_eq!(format_compact_number(1e-7), "1.00e-7");
    assert_eq!(format_compact_number(-1e-7), "-1.00e-7");
    assert_eq!(format_compact_number(5e-5), "5.00e-5");
    assert_eq!(format_compact_number(1.0 + 1e-9), "1");
    assert_eq!(ValueFormatter::fixed(12).format(1e-12), "0.000000000001");

    // 2.5-step rounding / exact midpoint preservation.
    assert_eq!(format_compact_number(0.25), "0.25");
    assert_eq!(format_compact_number(0.75), "0.75");
    assert_eq!(format_compact_number(-0.25), "-0.25");
    assert_eq!(format_compact_number(1.25), "1.25");
    assert_eq!(format_compact_number(1.75), "1.75");
    assert_eq!(format_compact_number(0.0025), "0.0025");
    assert_eq!(format_compact_number(0.0075), "0.0075");
    assert_eq!(format_compact_number(10_250.0), "10.3k");
    assert_eq!(format_compact_number(10_750.0), "10.8k");
}

#[test]
fn tooltip_analytics_handles_sub_nano_values_without_crushing_to_zero() {
    let mk = |index: usize, v: f64| HitBucket {
        index,
        label: format!("p{index}"),
        x: Some(f64::from(u32::try_from(index).unwrap_or(u32::MAX)) * 20.0),
        y: None,
        in_r: None,
        out_r: None,
        start_deg: None,
        end_deg: None,
        primary_value: Some(v),
        rows: vec![TooltipRow {
            name: Arc::from("S"),
            color: Arc::from("#6366f1"),
            raw: v,
            value: None,
            px: None,
            py: None,
            y_axis: adoreka_charts_core::YAxisSide::Left,
        }],
    };
    let scene = SceneIr {
        width: 300.0,
        height: 150.0,
        plot_box: PlotBox { x: 20.0, y: 10.0, w: 260.0, h: 120.0 },
        ops: Vec::new(),
        gradients: Vec::new(),
        hit_buckets: vec![mk(0, 1e-12), mk(1, 2e-12), mk(2, 3e-12)],
        hit_mode: HitMode::CartesianX,
        stats: SceneStats {
            bucket_totals: vec![1e-12, 2e-12, 3e-12],
            sorted_desc_totals: vec![3e-12, 2e-12, 1e-12],
            sum_abs: 6e-12,
            sum_signed: 6e-12,
            ..SceneStats::default()
        },
        formatter: None,
        y2_formatter: None,
        x_scale: None,
        y_scale: None,
        y2_scale: None,
        clip_marks: false,
        warnings: Vec::new(),
    };

    let a0 = compute_tooltip_analytics(&scene, &scene.hit_buckets[0]);
    let a1 = compute_tooltip_analytics(&scene, &scene.hit_buckets[1]);
    let a2 = compute_tooltip_analytics(&scene, &scene.hit_buckets[2]);
    assert_eq!(a2.rank, 1);
    assert_eq!(a1.rank, 2);
    assert_eq!(a0.rank, 3);
    approx(a1.prev_pct.expect("prev_pct"), 100.0, 1e-6, "2e-12 vs 1e-12");
    approx(a2.vs_avg_pct.expect("vs_avg_pct"), 50.0, 1e-6, "3e-12 vs avg 2e-12");
    approx(a2.share_of_all.expect("share_of_all"), 50.0, 1e-6, "3e-12 / 6e-12");
    approx(a2.row_max, 3e-12, 1e-24, "row_max must not clamp up to 1e-9");

    // Also exercise the un-indexed fallback path without precomputed stats.
    let mut fallback = scene;
    fallback.stats = SceneStats::default();
    let f0 = compute_tooltip_analytics(&fallback, &fallback.hit_buckets[0]);
    let f2 = compute_tooltip_analytics(&fallback, &fallback.hit_buckets[2]);
    assert_eq!(f2.rank, 1);
    assert_eq!(f0.rank, 3);
    approx(f2.share_of_all.expect("fallback share"), 50.0, 1e-6, "fallback 3e-12 / 6e-12");
}

#[test]
fn extreme_1e308_scales_and_dense_gap_lttb_never_overflow() {
    let lin =
        Scale::Linear { domain_min: -1e308, domain_max: 1e308, range_start: 0.0, range_end: 100.0 };
    assert!(lin.map(-1e308).is_finite());
    assert!(lin.map(1e308).is_finite());
    assert!(lin.invert(0.0).is_finite());
    assert!(lin.invert(50.0).is_finite());
    assert!(lin.invert(100.0).is_finite());
    approx(lin.invert(100.0), 1e308, 1e295, "invert(100) must not overflow to inf");

    // Finite d_span where `value - domain_min` overflows.
    let asym =
        Scale::Linear { domain_min: -1e308, domain_max: 5e307, range_start: 0.0, range_end: 100.0 };
    let mapped = asym.map(1e308);
    assert!(mapped.is_finite(), "mapped must be finite: {mapped}");

    // Log scale where domain_min == domain_max == 1e308 must not overflow lo * base.
    let extreme_log = Scale::Log {
        base: 10.0,
        domain_min: 1e308,
        domain_max: 1e308,
        range_start: 0.0,
        range_end: 100.0,
    };
    assert!(extreme_log.map(1e308).is_finite());
    assert!(extreme_log.invert(50.0).is_finite());

    // Dense alternating NaNs with ±1e308 values exercises gaps.rs distance calculation.
    let ys: Vec<f64> = (0..60)
        .map(|i| {
            if i % 3 == 1 {
                f64::NAN
            } else if i % 2 == 0 {
                1e308
            } else {
                -1e308
            }
        })
        .collect();
    let idxs = lttb_downsample_by(ys.len(), |i| ys[i], 10);
    assert!(!idxs.is_empty() && idxs.len() <= 10);
    assert_eq!(idxs[0], 0);
    assert_eq!(*idxs.last().expect("non-empty"), ys.len() - 1);
}

#[test]
fn log_ticks_respect_target_count_and_sub_decade_domains() {
    let wide = Scale::Log {
        base: 10.0,
        domain_min: 1.0,
        domain_max: 1e12,
        range_start: 0.0,
        range_end: 100.0,
    };
    let wide_ticks = wide.ticks(5);
    assert_eq!(wide_ticks.len(), 5, "expected 5 ticks, got {wide_ticks:?}");
    assert_eq!(wide_ticks, vec![1.0, 1e3, 1e6, 1e9, 1e12]);

    let sub = Scale::Log {
        base: 10.0,
        domain_min: 2.0,
        domain_max: 8.0,
        range_start: 0.0,
        range_end: 100.0,
    };
    let sub_ticks = sub.ticks(5);
    assert!(sub_ticks.len() >= 3, "sub-decade must emit interior ticks: {sub_ticks:?}");
    assert!(
        sub_ticks.iter().all(|&t| (2.0..=8.0).contains(&t)),
        "sub-decade ticks must stay in [2, 8]: {sub_ticks:?}"
    );

    let sub_1_10 = log_ticks(1.0, 10.0, 10.0);
    assert_eq!(sub_1_10, vec![1.0, 2.0, 5.0, 10.0]);

    let ultra_narrow = Scale::Log {
        base: 10.0,
        domain_min: 2.0,
        domain_max: 2.4,
        range_start: 0.0,
        range_end: 100.0,
    };
    let narrow_ticks = ultra_narrow.ticks(4);
    assert!(narrow_ticks.len() >= 2, "ultra-narrow fallback: {narrow_ticks:?}");
}

#[test]
fn time_ticks_calendar_accuracy_and_pre_1973_parsing() {
    // Pre-1973 timestamps.
    assert_eq!(parse_timestamp_ms("0"), Some(0.0));
    assert_eq!(parse_timestamp_ms("-86400000"), Some(-86_400_000.0));
    assert_eq!(parse_timestamp_ms("-14182940000"), Some(-14_182_940_000.0));
    assert_eq!(parse_timestamp_ms("31536000000"), Some(31_536_000_000.0));
    assert_eq!(parse_timestamp_ms("63072000000"), Some(63_072_000_000.0));
    // Still rejects small categorical integers and 10-digit Unix seconds.
    assert_eq!(parse_timestamp_ms("42"), None);
    assert_eq!(parse_timestamp_ms("1768435200"), None);

    // Calendar-accurate monthly ticks: every tick lands on day 01 (no 30d drift).
    let start_m = parse_timestamp_ms("2024-01-01").expect("2024-01-01");
    let end_m = parse_timestamp_ms("2024-12-31").expect("2024-12-31");
    let monthly = time_ticks(start_m, end_m, 12);
    assert_eq!(monthly.len(), 12, "expected 12 monthly ticks, got {monthly:?}");
    for &ts in &monthly {
        let lbl = format_timestamp_ms(ts, 86_400_000.0 * 30.0);
        assert!(lbl.ends_with(" 01"), "month tick drifted off 1st: {lbl}");
    }

    // Calendar-accurate yearly ticks across leap years: every tick is Jan 1 (no 365d drift).
    let start_y = parse_timestamp_ms("2020-01-01").expect("2020-01-01");
    let end_y = parse_timestamp_ms("2026-01-01").expect("2026-01-01");
    let yearly = time_ticks(start_y, end_y, 6);
    assert_eq!(yearly.len(), 7, "expected 2020..=2026, got {yearly:?}");
    for (idx, &ts) in yearly.iter().enumerate() {
        let expected_year = 2020 + idx;
        assert_eq!(
            format_timestamp_ms(ts, 86_400_000.0 * 400.0),
            format!("Jan {expected_year}"),
            "year tick drifted across leap year"
        );
    }
    let biyearly = time_ticks(start_y, end_y, 3);
    assert_eq!(biyearly.len(), 4, "expected 2020/2022/2024/2026, got {biyearly:?}");
    for (idx, &ts) in biyearly.iter().enumerate() {
        let expected_year = 2020 + idx * 2;
        assert_eq!(
            format_timestamp_ms(ts, 86_400_000.0 * 400.0),
            format!("Jan {expected_year}"),
            "2-year tick drifted across leap year"
        );
    }
}
