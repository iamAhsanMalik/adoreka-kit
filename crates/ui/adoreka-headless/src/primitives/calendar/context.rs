//! Shared reactive context for `calendar` primitives.

use dioxus::prelude::*;

use super::date::{CalendarDate, DateRange};

#[derive(Clone, Copy)]
pub(crate) struct CalendarCtx {
    pub view_date: Signal<CalendarDate>,
    pub selected: Signal<Option<CalendarDate>>,
    pub range: Signal<Option<DateRange>>,
    pub pending_start: Signal<Option<CalendarDate>>,
    pub is_range: bool,
    pub disabled: ReadSignal<bool>,
    pub on_select: Callback<CalendarDate>,
    pub on_range_change: Callback<DateRange>,
}

impl CalendarCtx {
    pub fn select_day(&mut self, date: CalendarDate) {
        if (self.disabled)() {
            return;
        }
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
}
