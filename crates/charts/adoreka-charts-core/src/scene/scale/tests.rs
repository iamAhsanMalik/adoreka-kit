//! Unit tests for axis scales, domains, and reference overlays.

use super::*;
use crate::data::YAxisSide;

#[test]
fn scale_domain_sanitize_filters_non_finite_and_swaps_inverted() {
    assert_eq!(ScaleDomain::fixed(100.0, 20.0).sanitize(), ScaleDomain::fixed(20.0, 100.0));
    assert_eq!(
        ScaleDomain::fixed(f64::NAN, 50.0).sanitize(),
        ScaleDomain { min: None, max: Some(50.0) }
    );
}

#[test]
fn linear_and_log_scales_round_trip_and_sub_decade_log() {
    let lin =
        Scale::Linear { domain_min: 0.0, domain_max: 100.0, range_start: 200.0, range_end: 0.0 };
    assert!((lin.map(50.0) - 100.0).abs() < 1e-6);
    assert!((lin.invert(100.0) - 50.0).abs() < 1e-6);

    let log = Scale::Log {
        base: 10.0,
        domain_min: 1.0,
        domain_max: 1000.0,
        range_start: 300.0,
        range_end: 0.0,
    };
    assert!((log.map(10.0) - 200.0).abs() < 1e-6);
    assert!((log.map(100.0) - 100.0).abs() < 1e-6);
    assert!((log.invert(100.0) - 100.0).abs() < 1e-4);
    assert_eq!(log.ticks(4), vec![1.0, 10.0, 100.0, 1000.0]);

    let sub_log = Scale::Log {
        base: 10.0,
        domain_min: 2.0,
        domain_max: 8.0,
        range_start: 100.0,
        range_end: 0.0,
    };
    assert!((sub_log.map(8.0) - 0.0).abs() < 1e-6);
    assert!((sub_log.invert(0.0) - 8.0).abs() < 1e-6);
}

#[test]
fn reference_line_and_band_support_y_axis() {
    let rl = ReferenceLine::new(50.0).with_y_axis(YAxisSide::Right);
    let rb = ReferenceBand::new(10.0, 40.0).with_y_axis(YAxisSide::Right);
    assert_eq!(rl.y_axis, YAxisSide::Right);
    assert_eq!(rb.y_axis, YAxisSide::Right);
}
