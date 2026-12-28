//! Time value representation, wrapping arithmetic, and segment digit helpers.

/// Wall-clock time value with wrapping arithmetic helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimeValue {
    /// Hour in 24-hour format (`0..=23`).
    pub hour: u8,
    /// Minute (`0..=59`).
    pub minute: u8,
    /// Second (`0..=59`).
    pub second: u8,
}

const fn wrap_add(val: u8, delta: i8, modulus: i16) -> u8 {
    // rem_euclid guarantees 0..modulus which fits in u8 for 24 and 60.
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
    {
        (val as i16 + delta as i16).rem_euclid(modulus) as u8
    }
}

impl TimeValue {
    /// Creates a normalized [`TimeValue`].
    pub const fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self { hour: hour % 24, minute: minute % 60, second: second % 60 }
    }
    /// Normalizes out-of-range fields modulo `24`, `60`, and `60`.
    #[must_use]
    pub const fn normalize(self) -> Self {
        Self::new(self.hour, self.minute, self.second)
    }
    /// Returns the 12-hour clock representation (`1..=12`).
    pub const fn hour_12(self) -> u8 {
        let h = self.normalize().hour;
        if h.is_multiple_of(12) { 12 } else { h % 12 }
    }
    /// Returns `true` when normalized `hour >= 12` (PM).
    pub const fn is_pm(self) -> bool {
        self.normalize().hour >= 12
    }
    /// Adds `delta` hours wrapping modulo 24.
    #[must_use]
    pub const fn add_hours(self, delta: i8) -> Self {
        let base = self.normalize();
        Self { hour: wrap_add(base.hour, delta, 24), ..base }
    }
    /// Adds `delta` minutes wrapping modulo 60.
    #[must_use]
    pub const fn add_minutes(self, delta: i8) -> Self {
        let base = self.normalize();
        Self { minute: wrap_add(base.minute, delta, 60), ..base }
    }
    /// Adds `delta` seconds wrapping modulo 60.
    #[must_use]
    pub const fn add_seconds(self, delta: i8) -> Self {
        let base = self.normalize();
        Self { second: wrap_add(base.second, delta, 60), ..base }
    }
    /// Switches AM to PM or PM to AM by toggling 12 hours.
    #[must_use]
    pub const fn toggle_period(self) -> Self {
        let base = self.normalize();
        Self { hour: (base.hour + 12) % 24, ..base }
    }
}

/// Editable component segment inside a [`super::Root`] time field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeSegmentKind {
    /// Hour segment.
    Hour,
    /// Minute segment.
    Minute,
    /// Second segment.
    Second,
}

impl TimeSegmentKind {
    pub(super) const fn slot_index(self) -> usize {
        match self {
            Self::Hour => 0,
            Self::Minute => 1,
            Self::Second => 2,
        }
    }
}

pub(super) fn apply_segment_digit(
    time: TimeValue,
    kind: TimeSegmentKind,
    hour_12: bool,
    prev: Option<u8>,
    digit: u8,
) -> (TimeValue, Option<u8>) {
    let (b, d) = (time.normalize(), digit % 10);
    let combined = prev.map_or(d, |p| p.saturating_mul(10).saturating_add(d));
    if kind == TimeSegmentKind::Hour && hour_12 {
        let (h12, buf) = if (1..=12).contains(&combined) {
            (combined, if prev.is_some() || d > 1 { None } else { Some(d) })
        } else if prev.is_some() && combined == 0 {
            (12, None)
        } else if d == 0 {
            return (b, Some(0));
        } else {
            (d, if d > 1 { None } else { Some(d) })
        };
        let h24 = (h12 % 12) + if b.is_pm() { 12 } else { 0 };
        return (TimeValue::new(h24, b.minute, b.second), buf);
    }
    let (max_val, cap) = if kind == TimeSegmentKind::Hour { (23, 2) } else { (59, 5) };
    let (val, buf) = (
        if combined <= max_val { combined } else { d },
        if prev.is_some() || d > cap { None } else { Some(d) },
    );
    let next = match kind {
        TimeSegmentKind::Hour => TimeValue::new(val, b.minute, b.second),
        TimeSegmentKind::Minute => TimeValue::new(b.hour, val, b.second),
        TimeSegmentKind::Second => TimeValue::new(b.hour, b.minute, val),
    };
    (next, buf)
}

pub(super) fn set_segment_bound(
    t: TimeValue,
    kind: TimeSegmentKind,
    h12: bool,
    max: bool,
) -> TimeValue {
    let b = t.normalize();
    let pm = if b.is_pm() { 12 } else { 0 };
    match (kind, max) {
        (TimeSegmentKind::Hour, false) if h12 => TimeValue::new(1 + pm, b.minute, b.second),
        (TimeSegmentKind::Hour, true) if h12 => TimeValue::new(pm, b.minute, b.second),
        (TimeSegmentKind::Hour, false) => TimeValue::new(0, b.minute, b.second),
        (TimeSegmentKind::Hour, true) => TimeValue::new(23, b.minute, b.second),
        (TimeSegmentKind::Minute, false) => TimeValue::new(b.hour, 0, b.second),
        (TimeSegmentKind::Minute, true) => TimeValue::new(b.hour, 59, b.second),
        (TimeSegmentKind::Second, false) => TimeValue::new(b.hour, b.minute, 0),
        (TimeSegmentKind::Second, true) => TimeValue::new(b.hour, b.minute, 59),
    }
}
