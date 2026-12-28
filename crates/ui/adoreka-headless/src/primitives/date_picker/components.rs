//! Compound root, input group, and separator components for `date_picker` primitives.

use std::collections::HashMap;

use dioxus::prelude::*;

use super::context::{DateBound, DatePickerCtx};
use crate::core::{
    data_flag, use_controlled, use_escape_layer, use_outside_dismiss_when, use_unique_id,
};
use crate::primitives::calendar::{CalendarDate, CalendarHostBridge, DateRange};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled popover open state.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Controlled selected date.
    #[props(default)]
    pub value: ReadSignal<Option<CalendarDate>>,
    /// Initial selected date when uncontrolled.
    #[props(default)]
    pub default_value: CalendarDate,
    /// Disables the picker.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Callback fired when the selected date changes.
    #[props(default)]
    pub on_value_change: Callback<CalendarDate>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Input`], [`super::Trigger`], and [`super::Popover`] elements.
    pub children: Element,
}

/// Top-level single-date picker container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let value = use_signal(|| props.default_value);
    let end_value = use_signal(|| props.default_value);
    let range = use_signal(|| None::<DateRange>);
    let empty_range = use_signal(|| None::<DateRange>);
    let root_id = use_unique_id();
    let trigger_id = use_unique_id();
    let popup_id = use_unique_id();
    let segment_ids = use_hook(|| CopyValue::new(HashMap::new()));
    let segment_mounted = use_hook(|| CopyValue::new(HashMap::new()));
    let ctx = DatePickerCtx {
        value,
        end_value,
        controlled_value: props.value,
        range,
        controlled_range: ReadSignal::new(empty_range),
        is_range: false,
        open,
        set_open,
        disabled: props.disabled,
        trigger_id,
        popup_id,
        on_change: props.on_value_change,
        on_range_change: Callback::default(),
        segment_ids,
        segment_mounted,
    };
    use_context_provider(|| ctx);
    let mut bridge_ctx = ctx;
    use_context_provider(|| CalendarHostBridge {
        initial_date: Callback::new(move |()| Some(bridge_ctx.peek_date(DateBound::Start))),
        initial_range: Callback::new(|()| None),
        on_pick_date: Callback::new(move |date| {
            bridge_ctx.update_bound(DateBound::Start, date);
            set_open.call(false);
        }),
        on_pick_range: Callback::default(),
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
    let selected_iso = ctx.effective_date(DateBound::Start).format_iso();
    rsx! {
        div {
            id: "{rid}",
            "data-slot": "date-picker",
            "data-state": if open() { "open" } else { "closed" },
            "data-value": "{selected_iso}",
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Accessible group label.
    #[props(default = "Date".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Segmented date controls.
    pub children: Element,
}

/// Grouping container for segmented date spinbuttons (`role="group"`).
#[component]
pub fn Input(props: InputProps) -> Element {
    rsx! {
        div {
            role: "group",
            aria_label: "{props.aria_label}",
            "data-slot": "date-picker-input",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Decorative date segment delimiter (`aria-hidden="true"`).
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    rsx! { span { aria_hidden: "true", "data-slot": "date-segment-sep", ..props.attributes, "-" } }
}
