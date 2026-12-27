//! Shared reactive context for `calendar` primitives.

use dioxus::prelude::*;

use super::date::{CalendarDate, DateRange};
use crate::core::dom;

#[derive(Clone, Copy)]
pub(crate) struct CalendarCtx {
    pub grid_id: Signal<String>,
    pub view_date: Signal<CalendarDate>,
    pub focused_date: Signal<CalendarDate>,
    pub selected: Signal<Option<CalendarDate>>,
    pub range: Signal<Option<DateRange>>,
    pub pending_start: Signal<Option<CalendarDate>>,
    pub is_range: bool,
    pub disabled: ReadSignal<bool>,
    pub on_select: Callback<CalendarDate>,
    pub on_range_change: Callback<DateRange>,
}

impl CalendarCtx {
    pub fn day_id(&self, date: CalendarDate) -> String {
        let gid = self.grid_id.peek();
        format!("{gid}-{}", date.format_iso())
    }

    pub fn select_day(&mut self, date: CalendarDate) {
        if (self.disabled)() {
            return;
        }
        self.focused_date.set(date);
        if self.is_range {
            let pending = *self.pending_start.read();
            if let Some(start) = pending {
                let next = DateRange::new(start, date);
                self.pending_start.set(None);
                self.range.set(Some(next));
                self.on_range_change.call(next);
            } else {
                self.pending_start.set(Some(date));
                self.range.set(Some(DateRange::new(date, date)));
            }
        } else {
            self.selected.set(Some(date));
            self.on_select.call(date);
        }
    }

    pub fn move_focus(&mut self, next: CalendarDate) {
        self.focused_date.set(next);
        let cur_view = *self.view_date.peek();
        if next.year != cur_view.year || next.month != cur_view.month {
            self.view_date.set(CalendarDate::new(next.year, next.month, 1));
        }
        dom::focus_element_by_id(&self.day_id(next));
    }

    pub fn cancel_pending_range(&mut self) {
        if self.pending_start.peek().is_some() {
            self.pending_start.set(None);
        }
    }

    pub fn is_selected(&self, date: CalendarDate) -> bool {
        if self.is_range {
            self.range.read().is_some_and(|r| r.start == date || r.end == date)
        } else {
            *self.selected.read() == Some(date)
        }
    }

    pub fn in_range(&self, date: CalendarDate) -> bool {
        self.is_range && self.range.read().is_some_and(|r| r.contains(date))
    }

    pub fn range_flags(&self, date: CalendarDate) -> (bool, bool, bool) {
        if !self.is_range {
            return (false, false, false);
        }
        self.range.read().map_or((false, false, false), |r| {
            let is_start = r.start == date;
            let is_end = r.end == date;
            let between = r.contains(date) && !is_start && !is_end;
            (is_start, is_end, between)
        })
    }
}
