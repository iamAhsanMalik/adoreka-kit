//! Shared reactive context for `calendar` primitives.

use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;

use super::date::{CalendarDate, DateRange};
use crate::core::dom;

/// Context bridge provided by host pickers (such as `date_picker`) to receive calendar picks.
#[derive(Clone, Copy)]
pub(crate) struct CalendarHostBridge {
    pub initial_date: Callback<(), Option<CalendarDate>>,
    pub initial_range: Callback<(), Option<DateRange>>,
    pub on_pick_date: Callback<CalendarDate>,
    pub on_pick_range: Callback<DateRange>,
}

#[derive(Clone, Copy)]
pub(crate) struct CalendarCtx {
    pub grid_id: Signal<String>,
    pub view_date: Signal<CalendarDate>,
    pub focused_date: Signal<CalendarDate>,
    pub selected: Signal<Option<CalendarDate>>,
    pub controlled_value: ReadSignal<Option<CalendarDate>>,
    pub range: Signal<Option<DateRange>>,
    pub controlled_range: ReadSignal<Option<DateRange>>,
    pub pending_start: Signal<Option<CalendarDate>>,
    pub min_date: Signal<Option<CalendarDate>>,
    pub max_date: Signal<Option<CalendarDate>>,
    pub disabled_dates: ReadSignal<Vec<CalendarDate>>,
    pub today: Signal<Option<CalendarDate>>,
    pub is_range: bool,
    pub disabled: ReadSignal<bool>,
    pub on_select: Callback<CalendarDate>,
    pub on_range_change: Callback<DateRange>,
    pub host_bridge: Option<CalendarHostBridge>,
    pub mounted_days: CopyValue<HashMap<CalendarDate, Rc<MountedData>>>,
    pub pending_focus: Signal<Option<CalendarDate>>,
}

impl CalendarCtx {
    pub fn day_id(&self, date: CalendarDate) -> String {
        let gid = self.grid_id.peek();
        format!("{gid}-{}", date.format_iso())
    }

    pub fn effective_selected(&self) -> Option<CalendarDate> {
        self.controlled_value.read().or_else(|| *self.selected.read())
    }

    pub fn effective_range(&self) -> Option<DateRange> {
        self.controlled_range.read().or_else(|| *self.range.read())
    }

    pub fn is_date_disabled(&self, date: CalendarDate) -> bool {
        if (self.disabled)() {
            return true;
        }
        if self.min_date.read().is_some_and(|min| date < min) {
            return true;
        }
        if self.max_date.read().is_some_and(|max| date > max) {
            return true;
        }
        self.disabled_dates.read().contains(&date)
    }

    pub fn is_prev_month_disabled(&self) -> bool {
        if (self.disabled)() {
            return true;
        }
        let view = *self.view_date.read();
        self.min_date.read().is_some_and(|min| (view.year, view.month) <= (min.year, min.month))
    }

    pub fn is_next_month_disabled(&self) -> bool {
        if (self.disabled)() {
            return true;
        }
        let view = *self.view_date.read();
        self.max_date.read().is_some_and(|max| (view.year, view.month) >= (max.year, max.month))
    }

    pub fn resolve_enabled_date(&self, target: CalendarDate, dir: i64) -> Option<CalendarDate> {
        let min = *self.min_date.peek();
        let max = *self.max_date.peek();
        let mut cursor = target;
        if let Some(lo) = min
            && cursor < lo
        {
            cursor = lo;
        }
        if let Some(hi) = max
            && cursor > hi
        {
            cursor = hi;
        }
        let step = if dir < 0 { -1 } else { 1 };
        for _ in 0..366 {
            if min.is_some_and(|lo| cursor < lo) || max.is_some_and(|hi| cursor > hi) {
                return None;
            }
            if !self.is_date_disabled(cursor) {
                return Some(cursor);
            }
            cursor = cursor.add_days(step);
        }
        None
    }

    pub fn select_day(&mut self, date: CalendarDate) {
        if self.is_date_disabled(date) {
            return;
        }
        self.focused_date.set(date);
        if self.is_range {
            let pending = *self.pending_start.read();
            if let Some(start) = pending {
                let next = DateRange::new(start, date);
                self.pending_start.set(None);
                if self.controlled_range.peek().is_none() {
                    self.range.set(Some(next));
                }
                self.on_range_change.call(next);
                if let Some(bridge) = self.host_bridge {
                    bridge.on_pick_range.call(next);
                }
            } else {
                self.pending_start.set(Some(date));
                if self.controlled_range.peek().is_none() {
                    self.range.set(Some(DateRange::new(date, date)));
                }
            }
        } else {
            if self.controlled_value.peek().is_none() {
                self.selected.set(Some(date));
            }
            self.on_select.call(date);
            if let Some(bridge) = self.host_bridge {
                bridge.on_pick_date.call(date);
            }
        }
    }

    pub fn shift_view_month(&mut self, delta: i32) {
        if (self.disabled)() {
            return;
        }
        if delta < 0 && self.is_prev_month_disabled() {
            return;
        }
        if delta > 0 && self.is_next_month_disabled() {
            return;
        }
        let next_view = self.view_date.peek().add_months(delta);
        let cur_focus = *self.focused_date.peek();
        let raw_focus = CalendarDate::new(next_view.year, next_view.month, cur_focus.day);
        let dir = if delta < 0 { -1 } else { 1 };
        let next_focus = self.resolve_enabled_date(raw_focus, dir).unwrap_or(raw_focus);
        self.view_date.set(next_view);
        self.focused_date.set(next_focus);
        self.pending_focus.set(Some(next_focus));
    }

    pub fn move_focus_dir(&mut self, raw_target: CalendarDate, dir: i64) {
        let Some(next) = self.resolve_enabled_date(raw_target, dir) else {
            return;
        };
        self.focused_date.set(next);
        let cur_view = *self.view_date.peek();
        if next.year != cur_view.year || next.month != cur_view.month {
            self.view_date.set(CalendarDate::new(next.year, next.month, 1));
            self.pending_focus.set(Some(next));
        } else {
            let mounted = self.mounted_days.try_peek().ok().and_then(|m| m.get(&next).cloned());
            dom::focus_mounted(mounted, &self.day_id(next));
        }
    }

    pub fn cancel_pending_range(&mut self) {
        if self.pending_start.peek().is_some() {
            self.pending_start.set(None);
        }
    }

    pub fn is_selected(&self, date: CalendarDate) -> bool {
        if self.is_range {
            self.effective_range().is_some_and(|r| r.start == date || r.end == date)
        } else {
            self.effective_selected() == Some(date)
        }
    }

    pub fn in_range(&self, date: CalendarDate) -> bool {
        self.is_range && self.effective_range().is_some_and(|r| r.contains(date))
    }

    pub fn range_flags(&self, date: CalendarDate) -> (bool, bool, bool) {
        if !self.is_range {
            return (false, false, false);
        }
        self.effective_range().map_or((false, false, false), |r| {
            let is_start = r.start == date;
            let is_end = r.end == date;
            let between = r.contains(date) && !is_start && !is_end;
            (is_start, is_end, between)
        })
    }
}
