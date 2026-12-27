//! Shared reactive context for `date_picker` primitives.

use dioxus::prelude::*;

use crate::primitives::calendar::CalendarDate;

#[derive(Clone, Copy)]
pub(crate) struct DatePickerCtx {
    pub value: Signal<CalendarDate>,
    pub open: Memo<bool>,
    pub set_open: Callback<bool>,
    pub disabled: ReadSignal<bool>,
    pub trigger_id: Signal<String>,
    pub popup_id: Signal<String>,
    pub on_change: Callback<CalendarDate>,
}

impl DatePickerCtx {
    pub fn update_date(&mut self, next: CalendarDate) {
        self.value.set(next);
        self.on_change.call(next);
    }
}
