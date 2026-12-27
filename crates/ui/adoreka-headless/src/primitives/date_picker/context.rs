//! Shared reactive context for `date_picker` primitives.

use dioxus::prelude::*;

use crate::primitives::calendar::{CalendarDate, DateRange};

#[derive(Clone, Copy)]
pub(crate) struct DatePickerCtx {
    pub value: Signal<CalendarDate>,
    pub range: Signal<Option<DateRange>>,
    pub is_range: bool,
    pub open: Memo<bool>,
    pub set_open: Callback<bool>,
    pub disabled: ReadSignal<bool>,
    pub trigger_id: Signal<String>,
    pub popup_id: Signal<String>,
    pub on_change: Callback<CalendarDate>,
    pub on_range_change: Callback<DateRange>,
}

impl DatePickerCtx {
    pub fn update_date(&mut self, next: CalendarDate) {
        self.value.set(next);
        if self.is_range {
            let end = self.range.peek().map_or(next, |r| r.end);
            let updated = DateRange::new(next, end);
            self.range.set(Some(updated));
            self.on_range_change.call(updated);
        } else {
            self.on_change.call(next);
        }
    }
}
