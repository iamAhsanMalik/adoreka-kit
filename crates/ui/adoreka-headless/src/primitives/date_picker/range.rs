//! Date-range picker root component preserving full `(start, end)` range state.

use dioxus::prelude::*;

use super::context::DatePickerCtx;
use crate::core::{
    data_flag, use_controlled, use_escape_layer, use_outside_dismiss_when, use_unique_id,
};
use crate::primitives::calendar::DateRange;

/// Props for [`Range`].
#[derive(Props, Clone, PartialEq)]
pub struct RangeProps {
    /// Controlled popover open state.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Initial date range.
    #[props(default)]
    pub default_value: Option<DateRange>,
    /// Disables the picker.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Callback fired when the selected date range changes.
    #[props(default)]
    pub on_value_change: Callback<DateRange>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Input`], [`super::Trigger`], and [`super::Popover`] elements.
    pub children: Element,
}

/// Top-level date-range picker container preserving both `start` and `end` bounds.
#[component]
pub fn Range(props: RangeProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let start = props.default_value.map(|r| r.start).unwrap_or_default();
    let value = use_signal(|| start);
    let range = use_signal(|| props.default_value);
    let root_id = use_unique_id();
    let trigger_id = use_unique_id();
    let popup_id = use_unique_id();
    use_context_provider(|| DatePickerCtx {
        value,
        range,
        is_range: true,
        open,
        set_open,
        disabled: props.disabled,
        trigger_id,
        popup_id,
        on_change: Callback::default(),
        on_range_change: props.on_value_change,
    });
    use_outside_dismiss_when(root_id, open, move || {
        if open() {
            set_open.call(false);
        }
    });
    use_escape_layer(open, move || {
        if open() {
            set_open.call(false);
        }
    });
    let rid = root_id.read().clone();
    let cur_range = *range.read();
    let range_start = cur_range.map(|r| r.start.format_iso());
    let range_end = cur_range.map(|r| r.end.format_iso());
    rsx! {
        div {
            id: "{rid}",
            role: "group",
            aria_label: "Date range",
            "data-slot": "date-range-picker",
            "data-state": if open() { "open" } else { "closed" },
            "data-disabled": data_flag((props.disabled)()),
            "data-range-start": range_start,
            "data-range-end": range_end,
            ..props.attributes,
            {props.children}
        }
    }
}
