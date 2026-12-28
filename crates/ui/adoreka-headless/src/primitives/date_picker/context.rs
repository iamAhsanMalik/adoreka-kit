//! Shared reactive context and segment editing helpers for `date_picker` primitives.

use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::core::dom;
use crate::primitives::calendar::{CalendarDate, DateRange};

/// Selects whether a date segment edits the start or end bound of a date picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum DateBound {
    /// Primary date value or range start bound.
    #[default]
    Start,
    /// Range end bound (used inside [`super::Range`]).
    End,
}

/// Identifies a calendar date input segment in canonical focus order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum SegmentKind {
    Year,
    Month,
    Day,
}

pub(crate) type SegmentKey = (DateBound, SegmentKind);

#[derive(Clone, Copy)]
pub(crate) struct DatePickerCtx {
    pub value: Signal<CalendarDate>,
    pub end_value: Signal<CalendarDate>,
    pub controlled_value: ReadSignal<Option<CalendarDate>>,
    pub range: Signal<Option<DateRange>>,
    pub controlled_range: ReadSignal<Option<DateRange>>,
    pub is_range: bool,
    pub open: Memo<bool>,
    pub set_open: Callback<bool>,
    pub disabled: ReadSignal<bool>,
    pub trigger_id: Signal<String>,
    pub popup_id: Signal<String>,
    pub on_change: Callback<CalendarDate>,
    pub on_range_change: Callback<DateRange>,
    pub segment_ids: CopyValue<HashMap<SegmentKey, String>>,
    pub segment_mounted: CopyValue<HashMap<SegmentKey, Rc<MountedData>>>,
}

impl DatePickerCtx {
    pub fn effective_range(&self) -> Option<DateRange> {
        self.controlled_range.read().or_else(|| *self.range.read())
    }

    pub fn effective_date(&self, bound: DateBound) -> CalendarDate {
        if self.is_range {
            let cur_range = self.effective_range();
            match bound {
                DateBound::Start => cur_range.map_or_else(|| *self.value.read(), |r| r.start),
                DateBound::End => cur_range.map_or_else(|| *self.end_value.read(), |r| r.end),
            }
        } else {
            self.controlled_value.read().unwrap_or_else(|| *self.value.read())
        }
    }

    pub fn peek_date(&self, bound: DateBound) -> CalendarDate {
        if self.is_range {
            let cur_range = self.controlled_range.peek().or_else(|| *self.range.peek());
            match bound {
                DateBound::Start => cur_range.map_or_else(|| *self.value.peek(), |r| r.start),
                DateBound::End => cur_range.map_or_else(|| *self.end_value.peek(), |r| r.end),
            }
        } else {
            self.controlled_value.peek().unwrap_or_else(|| *self.value.peek())
        }
    }

    pub fn update_bound(&mut self, bound: DateBound, next: CalendarDate) {
        if self.is_range {
            if next.year < 1000 {
                return;
            }
            let (start, end) = match bound {
                DateBound::Start => {
                    self.value.set(next);
                    (next, self.peek_date(DateBound::End))
                }
                DateBound::End => {
                    self.end_value.set(next);
                    (self.peek_date(DateBound::Start), next)
                }
            };
            let updated = DateRange::new(start, end);
            if self.controlled_range.peek().is_none() {
                self.range.set(Some(updated));
            }
            self.on_range_change.call(updated);
        } else {
            if self.controlled_value.peek().is_none() {
                self.value.set(next);
            }
            self.on_change.call(next);
        }
    }

    pub fn apply_range(&mut self, next: DateRange) {
        self.value.set(next.start);
        self.end_value.set(next.end);
        if self.controlled_range.peek().is_none() {
            self.range.set(Some(next));
        }
        self.on_range_change.call(next);
    }

    pub fn register_segment(&mut self, key: SegmentKey, id: String, node: Option<Rc<MountedData>>) {
        if let Ok(mut ids) = self.segment_ids.try_write() {
            ids.insert(key, id);
        }
        if let Some(el) = node
            && let Ok(mut map) = self.segment_mounted.try_write()
        {
            map.insert(key, el);
        }
    }

    pub fn unregister_segment(&mut self, key: SegmentKey, id: &str) {
        if let Ok(mut ids) = self.segment_ids.try_write()
            && ids.get(&key).is_some_and(|cur| cur == id)
        {
            ids.remove(&key);
            if let Ok(mut map) = self.segment_mounted.try_write() {
                map.remove(&key);
            }
        }
    }

    pub fn move_segment(&self, current: SegmentKey, delta: isize) {
        let Ok(ids) = self.segment_ids.try_peek() else { return };
        let mut keys: Vec<SegmentKey> = ids.keys().copied().collect();
        keys.sort();
        let Some(pos) = keys.iter().position(|k| *k == current) else { return };
        let last = keys.len().saturating_sub(1);
        let target_pos = if delta < 0 {
            pos.saturating_sub((-delta) as usize)
        } else {
            (pos + delta as usize).min(last)
        };
        let Some(target_key) = keys.get(target_pos).copied() else { return };
        let Some(target_id) = ids.get(&target_key) else { return };
        let mounted =
            self.segment_mounted.try_peek().ok().and_then(|m| m.get(&target_key).cloned());
        dom::focus_mounted(mounted, target_id);
    }
}

pub(crate) fn apply_year_digit(
    buf: &str,
    digit: char,
    cur: CalendarDate,
) -> (String, CalendarDate, bool) {
    let mut next_buf = if buf.len() >= 4 { String::new() } else { buf.to_owned() };
    next_buf.push(digit);
    if next_buf.len() < 4 {
        // Hold partial 1..3-digit input in the buffer so leap days and range bounds stay intact.
        return (next_buf, cur, false);
    }
    let parsed = next_buf.parse::<i32>().unwrap_or(cur.year);
    let next_date =
        if parsed >= 1 { CalendarDate::new(parsed.min(9999), cur.month, cur.day) } else { cur };
    (String::new(), next_date, true)
}

pub(crate) fn apply_month_digit(
    buf: &str,
    digit: char,
    cur: CalendarDate,
) -> (String, CalendarDate, bool) {
    let d = digit.to_digit(10).unwrap_or(0);
    if buf.is_empty() {
        if d >= 2 {
            return (String::new(), CalendarDate::new(cur.year, d as u8, cur.day), true);
        }
        let next_date = if d == 1 { CalendarDate::new(cur.year, 1, cur.day) } else { cur };
        return (digit.to_string(), next_date, false);
    }
    let combined = format!("{buf}{digit}");
    let val = combined.parse::<u32>().unwrap_or(0);
    if (1..=12).contains(&val) {
        (String::new(), CalendarDate::new(cur.year, val as u8, cur.day), true)
    } else if (2..=9).contains(&d) {
        (String::new(), CalendarDate::new(cur.year, d as u8, cur.day), true)
    } else {
        let next_date = if d == 1 { CalendarDate::new(cur.year, 1, cur.day) } else { cur };
        (digit.to_string(), next_date, false)
    }
}

pub(crate) fn apply_day_digit(
    buf: &str,
    digit: char,
    cur: CalendarDate,
) -> (String, CalendarDate, bool) {
    let max_d = u32::from(CalendarDate::days_in_month(cur.year, cur.month));
    let d = digit.to_digit(10).unwrap_or(0);
    if buf.is_empty() {
        if d > max_d / 10 {
            return (String::new(), CalendarDate::new(cur.year, cur.month, d as u8), true);
        }
        let next_date = if d >= 1 { CalendarDate::new(cur.year, cur.month, d as u8) } else { cur };
        return (digit.to_string(), next_date, false);
    }
    let combined = format!("{buf}{digit}");
    let val = combined.parse::<u32>().unwrap_or(0);
    if (1..=max_d).contains(&val) {
        (String::new(), CalendarDate::new(cur.year, cur.month, val as u8), true)
    } else if d > max_d / 10 {
        (String::new(), CalendarDate::new(cur.year, cur.month, d as u8), true)
    } else {
        let next_date = if d >= 1 { CalendarDate::new(cur.year, cur.month, d as u8) } else { cur };
        (digit.to_string(), next_date, false)
    }
}

pub(crate) fn apply_segment_backspace(
    kind: SegmentKind,
    buf: &str,
    cur: CalendarDate,
) -> (String, CalendarDate) {
    if !buf.is_empty() {
        let mut next_buf = buf.to_owned();
        next_buf.pop();
        if kind == SegmentKind::Year {
            return (next_buf, cur);
        }
        let next_date = match (kind, next_buf.parse::<i32>().ok().filter(|&v| v >= 1)) {
            (SegmentKind::Month, Some(m)) => CalendarDate::new(cur.year, m as u8, cur.day),
            (SegmentKind::Day, Some(d)) => CalendarDate::new(cur.year, cur.month, d as u8),
            _ => cur,
        };
        return (next_buf, next_date);
    }
    let next_date = match kind {
        SegmentKind::Year => CalendarDate::new((cur.year / 10).max(1), cur.month, cur.day),
        SegmentKind::Month => CalendarDate::new(cur.year, (cur.month / 10).max(1), cur.day),
        SegmentKind::Day => CalendarDate::new(cur.year, cur.month, (cur.day / 10).max(1)),
    };
    (String::new(), next_date)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_year_typing_preserves_leap_day() {
        let leap = CalendarDate::new(2024, 2, 29);
        let (b1, d1, adv1) = apply_year_digit("", '2', leap);
        assert_eq!((b1.as_str(), d1, adv1), ("2", leap, false));
        let (b2, d2, adv2) = apply_year_digit(&b1, '0', d1);
        assert_eq!((b2.as_str(), d2, adv2), ("20", leap, false));
        let (b3, d3, adv3) = apply_year_digit(&b2, '2', d2);
        assert_eq!((b3.as_str(), d3, adv3), ("202", leap, false));
        let (b4, d4, adv4) = apply_year_digit(&b3, '8', d3);
        assert_eq!((b4.as_str(), d4, adv4), ("", CalendarDate::new(2028, 2, 29), true));
    }
}
