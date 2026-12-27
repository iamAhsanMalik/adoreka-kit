//! Pure-Rust Gregorian calendar date math and range helpers (zero external deps).

/// Calendar date in the proleptic Gregorian calendar (`month` `1..=12`, `day` `1..=31`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    /// Four-digit Gregorian year.
    pub year: i32,
    /// Month number (`1..=12`).
    pub month: u8,
    /// Day of month (`1..=31`).
    pub day: u8,
}

impl CalendarDate {
    /// Constructs a normalized [`CalendarDate`] clamped to valid month and day bounds.
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        let m = if month < 1 {
            1
        } else if month > 12 {
            12
        } else {
            month
        };
        let max_d = Self::days_in_month(year, m);
        let d = if day < 1 {
            1
        } else if day > max_d {
            max_d
        } else {
            day
        };
        Self { year, month: m, day: d }
    }

    /// Returns `true` if `year` is a Gregorian leap year.
    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    /// Returns the number of days in `(year, month)`.
    pub const fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            _ => 30,
        }
    }

    /// Returns the weekday index (`0 = Sunday ..= 6 = Saturday`) via Sakamoto's formula.
    pub const fn weekday(self) -> u8 {
        let y = if self.month < 3 { self.year - 1 } else { self.year };
        let offset = match self.month {
            2 | 3 | 11 => 3,
            4 | 7 => 6,
            5 => 1,
            6 => 4,
            8 => 2,
            9 | 12 => 5,
            _ => 0,
        };
        let w = (y + y / 4 - y / 100 + y / 400 + offset + self.day as i32).rem_euclid(7);
        w as u8
    }

    /// Converts the date to days since Unix epoch (`1970-01-01`).
    const fn to_days(self) -> i64 {
        let y = self.year as i64 - if self.month <= 2 { 1 } else { 0 };
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let m = self.month as i64;
        let mp = if m > 2 { m - 3 } else { m + 9 };
        let doy = (153 * mp + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// Converts days since Unix epoch (`1970-01-01`) back to a [`CalendarDate`].
    const fn from_days(z: i64) -> Self {
        let z = z + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
        Self { year, month: m as u8, day: d as u8 }
    }

    /// Returns a new [`CalendarDate`] shifted by `delta` days.
    #[must_use]
    pub const fn add_days(self, delta: i64) -> Self {
        Self::from_days(self.to_days() + delta)
    }

    /// Returns a new [`CalendarDate`] shifted by `delta` months, clamping day to month end.
    #[must_use]
    pub const fn add_months(self, delta: i32) -> Self {
        let total = self.year * 12 + (self.month as i32 - 1) + delta;
        let year = total.div_euclid(12);
        let month = (total.rem_euclid(12) + 1) as u8;
        Self::new(year, month, self.day)
    }

    /// Formats the date as `YYYY-MM-DD`.
    pub fn format_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Returns the human-readable English month name.
    pub const fn month_name(self) -> &'static str {
        match self.month {
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            12 => "December",
            _ => "January",
        }
    }

    /// Returns the Sunday-start weeks matrix covering the month containing `self`.
    pub fn month_grid_weeks(self) -> Vec<Vec<Self>> {
        let first = Self::new(self.year, self.month, 1);
        let lead = i64::from(first.weekday());
        let days = i64::from(Self::days_in_month(self.year, self.month));
        let total_cells = lead + days;
        let rows = (total_cells + 6) / 7;
        let mut cursor = first.add_days(-lead);
        let mut weeks = Vec::with_capacity(rows as usize);
        for _ in 0..rows {
            let mut week = Vec::with_capacity(7);
            for _ in 0..7 {
                week.push(cursor);
                cursor = cursor.add_days(1);
            }
            weeks.push(week);
        }
        weeks
    }
}

impl Default for CalendarDate {
    fn default() -> Self {
        Self { year: 2026, month: 1, day: 1 }
    }
}

/// Inclusive calendar date interval normalized so `start <= end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    /// Start date (inclusive).
    pub start: CalendarDate,
    /// End date (inclusive).
    pub end: CalendarDate,
}

impl DateRange {
    /// Constructs a normalized [`DateRange`] where `start <= end`.
    #[must_use]
    pub fn new(a: CalendarDate, b: CalendarDate) -> Self {
        if a <= b { Self { start: a, end: b } } else { Self { start: b, end: a } }
    }

    /// Returns `true` when `date` falls inside `[start, end]`.
    pub fn contains(self, date: CalendarDate) -> bool {
        date >= self.start && date <= self.end
    }
}
