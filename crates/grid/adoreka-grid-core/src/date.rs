//! Dependency-free proleptic Gregorian calendar date helpers (Howard Hinnant algorithm).

/// A calendar date (`YYYY-MM-DD`) supporting ordering, arithmetic, and weekday queries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GridDate {
    /// Four-digit proleptic Gregorian year.
    pub year: i32,
    /// Month number in `1..=12`.
    pub month: u32,
    /// Day of month in `1..=31`.
    pub day: u32,
}

impl GridDate {
    /// Creates a new [`GridDate`] from year, month, and day components.
    pub const fn new(year: i32, month: u32, day: u32) -> Self {
        Self { year, month, day }
    }

    /// Parses an ISO `YYYY-MM-DD` string, returning `None` if malformed or out of range.
    pub fn parse(raw: &str) -> Option<Self> {
        let mut parts = raw.trim().splitn(3, '-');
        let year = parts.next()?.parse::<i32>().ok()?;
        let month = parts.next()?.parse::<u32>().ok()?;
        let day = parts.next()?.parse::<u32>().ok()?;
        if (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day) {
            Some(Self::new(year, month, day))
        } else {
            None
        }
    }

    /// Formats this date as ISO `YYYY-MM-DD`.
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Returns this date shifted by `days` (negative moves earlier).
    #[must_use]
    pub fn add_days(self, days: i64) -> Self {
        Self::from_epoch(self.days_from_epoch().saturating_add(days))
    }

    /// Returns the day of week with `0 = Sunday` through `6 = Saturday`.
    pub fn weekday(self) -> u32 {
        // 1970-01-01 was Thursday (4 in Sunday-indexed week).
        u32::try_from(self.days_from_epoch().saturating_add(4).rem_euclid(7)).unwrap_or(0)
    }

    fn days_from_epoch(self) -> i64 {
        let y = i64::from(if self.month <= 2 { self.year - 1 } else { self.year });
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let d = i64::from(self.day);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    fn from_epoch(days: i64) -> Self {
        let z = days.saturating_add(719_468);
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = if month <= 2 { y + 1 } else { y };
        let y_i32 = i32::try_from(year).unwrap_or(if year < 0 { i32::MIN } else { i32::MAX });
        let m_u32 = u32::try_from(month).unwrap_or(1);
        let d_u32 = u32::try_from(day).unwrap_or(1);
        Self::new(y_i32, m_u32, d_u32)
    }
}

/// Returns `true` if `year` is a proleptic Gregorian leap year.
pub const fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Returns the number of days in `month` (`1..=12`) for `year`.
pub const fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Shifts `(year, month)` by `delta` months, wrapping across year boundaries.
pub fn step_month(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let m0 = month.cast_signed().saturating_sub(1).saturating_add(delta);
    let next_year = year.saturating_add(m0.div_euclid(12));
    let next_month = m0.rem_euclid(12).cast_unsigned().saturating_add(1);
    (next_year, next_month)
}
