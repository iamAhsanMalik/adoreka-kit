//! Unit tests for UTC timestamp parsing, formatting, and time-axis ticks.

// Tests assert exact integer-valued UTC Unix millisecond timestamps.
#![allow(clippy::float_cmp)]

use super::*;

#[test]
fn iso_parsing_valid_dates_fractions_and_timezones() {
    let jan15 = parse_timestamp_ms("2026-01-15").unwrap();
    assert_eq!(jan15, 1_768_435_200_000.0);
    let jan15_time = parse_timestamp_ms("2026-01-15T14:30:00Z").unwrap();
    assert_eq!(jan15_time, jan15 + (14.0 * 3600.0 + 30.0 * 60.0) * 1000.0);

    let with_frac = parse_timestamp_ms("2026-01-15T14:30:00.25Z").unwrap();
    assert_eq!(with_frac, jan15_time + 250.0);

    let with_millis = parse_timestamp_ms("2026-01-15T14:30:00.007Z").unwrap();
    assert_eq!(with_millis, jan15_time + 7.0);

    let plus_offset = parse_timestamp_ms("2026-01-15T20:00:00+05:30").unwrap();
    assert_eq!(plus_offset, jan15_time);

    let minus_compact = parse_timestamp_ms("2026-01-15T10:30:00-0400").unwrap();
    assert_eq!(minus_compact, jan15_time);

    assert!(parse_timestamp_ms("2024-02-29").is_some());
    assert!(parse_timestamp_ms("2000-02-29").is_some());

    assert_eq!(parse_timestamp_ms("2024"), parse_timestamp_ms("2024-01-01T00:00:00Z"));
    assert_eq!(parse_timestamp_ms("2024-03"), parse_timestamp_ms("2024-03-01T00:00:00Z"));
    assert_eq!(parse_timestamp_ms("20260101"), parse_timestamp_ms("2026-01-01T00:00:00Z"));
    assert_eq!(parse_timestamp_ms("1768435200000"), Some(1_768_435_200_000.0));
    assert_eq!(parse_timestamp_ms("20260231"), None);
    assert_eq!(parse_timestamp_ms("42"), None);
    assert_eq!(parse_timestamp_ms("1768435200"), None);
}

#[test]
fn iso_parsing_rejects_utf8_impossible_dates_and_garbage() {
    assert_eq!(parse_timestamp_ms("éééé-01-01"), None);
    assert_eq!(parse_timestamp_ms("2026-01-15🚀"), None);
    assert_eq!(parse_timestamp_ms("日本語のラベルです"), None);

    assert_eq!(parse_timestamp_ms("2026-02-31"), None);
    assert_eq!(parse_timestamp_ms("2026-02-29"), None);
    assert_eq!(parse_timestamp_ms("1900-02-29"), None);
    assert_eq!(parse_timestamp_ms("2026-04-31"), None);
    assert_eq!(parse_timestamp_ms("2026-13-01"), None);
    assert_eq!(parse_timestamp_ms("2026-01-15T25:00:00Z"), None);
    assert_eq!(parse_timestamp_ms("2026-01-15T12:60:00Z"), None);
    assert_eq!(parse_timestamp_ms("2026-01-15T12:00:60Z"), None);
    assert_eq!(parse_timestamp_ms("2026-01-15T12:00:00+24:00"), None);
    assert_eq!(parse_timestamp_ms("2026-01-15T12:00:00+05:60"), None);
    assert_eq!(parse_timestamp_ms("2026-01-15T12:00:00Zgarbage"), None);
    assert_eq!(parse_timestamp_ms("2026-01-15garbage"), None);
    assert_eq!(parse_timestamp_ms("2026-01-15T12:00:00."), None);
}

#[test]
fn time_ticks_and_formatting_cover_subsecond_and_century_spans() {
    let jan15 = parse_timestamp_ms("2026-01-15").unwrap();
    assert_eq!(format_timestamp_ms(jan15, 86_400_000.0 * 30.0), "Jan 15");
    assert_eq!(format_timestamp_ms(jan15, 86_400_000.0 * 400.0), "Jan 2026");
    assert_eq!(format_timestamp_ms(jan15 + 123.0, 2_000.0), "00:00:00.123");

    let sub_ticks = time_ticks(0.0, 800.0, 4);
    assert!(sub_ticks.len() >= 3 && sub_ticks.len() <= 10);

    let year_ms = 31_536_000_000.0;
    let century_ticks = time_ticks(0.0, year_ms * 100.0, 5);
    assert!(century_ticks.len() >= 3 && century_ticks.len() <= 10);
}
