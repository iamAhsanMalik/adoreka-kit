//! Calendar-accurate time-axis tick generation for UTC Unix millisecond timestamps.

use super::ymd_hms_to_unix_ms;

const MAX_SAFE_MS: f64 = 8.64e15;
const WEEK_MS: f64 = 604_800_000.0;
const MONTH_AVG_MS: f64 = 30.5 * 86_400_000.0;
const YEAR_AVG_MS: f64 = 365.25 * 86_400_000.0;
const MAX_TICKS: usize = 64;

const FIXED_STEPS_MS: &[f64] = &[
    1.0,
    5.0,
    10.0,
    50.0,
    100.0,
    250.0,
    500.0,
    1_000.0,
    5_000.0,
    15_000.0,
    60_000.0,
    300_000.0,
    900_000.0,
    3_600_000.0,
    21_600_000.0,
    86_400_000.0,
    WEEK_MS,
];

#[derive(Clone, Copy)]
enum CalendarStep {
    Months(i64),
    Years(i64),
}

/// Converts UTC Unix milliseconds into civil `(year, month, day)`.
#[inline]
pub(super) fn unix_ms_to_ymd(ms: f64) -> (i64, u32, u32) {
    let total_secs = (ms / 1000.0).floor() as i64;
    let days = total_secs.div_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    (y, m as u32, d as u32)
}

fn pick_calendar_step(ideal_ms: f64) -> CalendarStep {
    const TABLE: &[(CalendarStep, f64)] = &[
        (CalendarStep::Months(1), MONTH_AVG_MS),
        (CalendarStep::Months(3), MONTH_AVG_MS * 3.0),
        (CalendarStep::Months(6), MONTH_AVG_MS * 6.0),
        (CalendarStep::Years(1), YEAR_AVG_MS),
        (CalendarStep::Years(2), YEAR_AVG_MS * 2.0),
        (CalendarStep::Years(5), YEAR_AVG_MS * 5.0),
        (CalendarStep::Years(10), YEAR_AVG_MS * 10.0),
        (CalendarStep::Years(25), YEAR_AVG_MS * 25.0),
        (CalendarStep::Years(50), YEAR_AVG_MS * 50.0),
        (CalendarStep::Years(100), YEAR_AVG_MS * 100.0),
    ];
    // Allow 0.5% leap-day tolerance so exact N-year spans select the matching N-year step.
    let target = ideal_ms * 0.995;
    for &(step, nominal) in TABLE {
        if nominal >= target {
            return step;
        }
    }
    let years = (ideal_ms / YEAR_AVG_MS).ceil().clamp(100.0, 100_000.0) as i64;
    CalendarStep::Years(years)
}

fn calendar_time_ticks(min_ms: f64, max_ms: f64, step: CalendarStep) -> Vec<f64> {
    let (y, m, _) = unix_ms_to_ymd(min_ms);
    let mut out = Vec::new();
    match step {
        CalendarStep::Months(step_m) => {
            let mut idx = y * 12 + (i64::from(m) - 1);
            let start_ts = ymd_hms_to_unix_ms(y, m, 1, 0, 0, 0, 0.0, 0);
            if start_ts < min_ms {
                idx = idx.saturating_add(1);
            }
            let rem = idx.rem_euclid(step_m);
            if rem != 0 {
                idx = idx.saturating_add(step_m - rem);
            }
            while out.len() < MAX_TICKS {
                let cy = idx.div_euclid(12);
                let cm = (idx.rem_euclid(12) + 1) as u32;
                let ts = ymd_hms_to_unix_ms(cy, cm, 1, 0, 0, 0, 0.0, 0);
                if !ts.is_finite() || ts > max_ms + 0.5 {
                    break;
                }
                out.push(ts);
                match idx.checked_add(step_m) {
                    Some(next) if next > idx => idx = next,
                    _ => break,
                }
            }
        }
        CalendarStep::Years(step_y) => {
            let mut cy = y;
            let start_ts = ymd_hms_to_unix_ms(cy, 1, 1, 0, 0, 0, 0.0, 0);
            if start_ts < min_ms {
                cy = cy.saturating_add(1);
            }
            let rem = cy.rem_euclid(step_y);
            if rem != 0 {
                cy = cy.saturating_add(step_y - rem);
            }
            while out.len() < MAX_TICKS {
                let ts = ymd_hms_to_unix_ms(cy, 1, 1, 0, 0, 0, 0.0, 0);
                if !ts.is_finite() || ts > max_ms + 0.5 {
                    break;
                }
                out.push(ts);
                match cy.checked_add(step_y) {
                    Some(next) if next > cy => cy = next,
                    _ => break,
                }
            }
        }
    }
    if out.is_empty() {
        out.push(min_ms);
        out.push(max_ms);
    }
    out
}

fn fixed_step_ticks(min_ms: f64, max_ms: f64, step: f64) -> Vec<f64> {
    let start = (min_ms / step).ceil() * step;
    let mut out = Vec::new();
    let mut cur = start;
    while cur <= max_ms + 0.5 && out.len() < MAX_TICKS {
        out.push(cur);
        let next = cur + step;
        if !next.is_finite() || next <= cur {
            break;
        }
        cur = next;
    }
    if out.is_empty() {
        out.push(min_ms);
        out.push(max_ms);
    }
    out
}

/// Computes clean UTC timestamp ticks in milliseconds covering `[min_ms, max_ms]`.
/// Supports sub-second spans down to `1 ms` and uses calendar-accurate month/year stepping
/// (aligned to the 1st of each month or Jan 1) for spans exceeding one week.
pub fn time_ticks(min_ms: f64, max_ms: f64, target_count: usize) -> Vec<f64> {
    if !min_ms.is_finite() || !max_ms.is_finite() {
        return Vec::new();
    }
    if max_ms <= min_ms {
        return vec![min_ms];
    }
    let count = target_count.max(2);
    let ideal = (max_ms / count as f64) - (min_ms / count as f64);
    if !ideal.is_finite() || ideal <= 0.0 {
        return vec![min_ms, max_ms];
    }
    if let Some(&step) = FIXED_STEPS_MS.iter().find(|&&s| s >= ideal) {
        return fixed_step_ticks(min_ms, max_ms, step);
    }
    if min_ms.abs() <= MAX_SAFE_MS && max_ms.abs() <= MAX_SAFE_MS {
        return calendar_time_ticks(min_ms, max_ms, pick_calendar_step(ideal));
    }
    let years = (ideal / YEAR_AVG_MS).ceil().max(100.0);
    fixed_step_ticks(min_ms, max_ms, years * YEAR_AVG_MS)
}
