//! Compound RSX components for `date_picker` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::DatePickerCtx;
use crate::core::{
    aria_bool, data_flag, use_controlled, use_global_escape_listener, use_unique_id,
};
use crate::primitives::calendar::{CalendarDate, DateRange};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled popover open state.
    pub open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Initial selected date.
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
    /// Child [`Input`], [`Trigger`], and [`Popover`] elements.
    pub children: Element,
}

/// Top-level single-date picker container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let value = use_signal(|| props.default_value);
    let popup_id = use_unique_id();
    use_context_provider(|| DatePickerCtx {
        value,
        open,
        set_open,
        disabled: props.disabled,
        popup_id,
        on_change: props.on_value_change,
    });
    use_global_escape_listener(move || {
        if open() {
            set_open.call(false);
        }
    });
    rsx! {
        div {
            "data-slot": "date-picker",
            "data-state": if open() { "open" } else { "closed" },
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Range`].
#[derive(Props, Clone, PartialEq)]
pub struct RangeProps {
    /// Initial date range.
    #[props(default)]
    pub default_value: Option<DateRange>,
    /// Disables the picker.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Input`], [`Trigger`], and [`Popover`] elements.
    pub children: Element,
}

/// Top-level date-range picker container.
#[component]
pub fn Range(props: RangeProps) -> Element {
    let (open, set_open) =
        use_controlled(ReadSignal::new(use_signal(|| None)), false, Callback::default());
    let start = props.default_value.map(|r| r.start).unwrap_or_default();
    let value = use_signal(|| start);
    let popup_id = use_unique_id();
    use_context_provider(|| DatePickerCtx {
        value,
        open,
        set_open,
        disabled: props.disabled,
        popup_id,
        on_change: Callback::default(),
    });
    use_global_escape_listener(move || {
        if open() {
            set_open.call(false);
        }
    });
    rsx! {
        div {
            "data-slot": "date-range-picker",
            "data-state": if open() { "open" } else { "closed" },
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

/// Props for [`YearSegment`].
#[derive(Props, Clone, PartialEq)]
pub struct YearSegmentProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Year spinbutton (`role="spinbutton"`).
#[component]
pub fn YearSegment(props: YearSegmentProps) -> Element {
    let mut ctx = use_context::<DatePickerCtx>();
    let d = *ctx.value.read();
    let is_disabled = (ctx.disabled)();
    rsx! {
        button {
            r#type: "button",
            role: "spinbutton",
            aria_label: "Year",
            aria_valuemin: "1",
            aria_valuemax: "9999",
            aria_valuenow: "{d.year}",
            disabled: is_disabled,
            "data-slot": "date-segment-year",
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::ArrowUp) => {
                    evt.prevent_default();
                    ctx.update_date(CalendarDate::new(d.year + 1, d.month, d.day));
                }
                Key::Named(NamedKey::ArrowDown) => {
                    evt.prevent_default();
                    ctx.update_date(CalendarDate::new((d.year - 1).max(1), d.month, d.day));
                }
                _ => {}
            },
            ..props.attributes,
            "{d.year:04}"
        }
    }
}

/// Props for [`MonthSegment`].
#[derive(Props, Clone, PartialEq)]
pub struct MonthSegmentProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Month spinbutton (`role="spinbutton"`).
#[component]
pub fn MonthSegment(props: MonthSegmentProps) -> Element {
    let mut ctx = use_context::<DatePickerCtx>();
    let d = *ctx.value.read();
    let is_disabled = (ctx.disabled)();
    rsx! {
        button {
            r#type: "button",
            role: "spinbutton",
            aria_label: "Month",
            aria_valuemin: "1",
            aria_valuemax: "12",
            aria_valuenow: "{d.month}",
            disabled: is_disabled,
            "data-slot": "date-segment-month",
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::ArrowUp) => {
                    evt.prevent_default();
                    ctx.update_date(d.add_months(1));
                }
                Key::Named(NamedKey::ArrowDown) => {
                    evt.prevent_default();
                    ctx.update_date(d.add_months(-1));
                }
                _ => {}
            },
            ..props.attributes,
            "{d.month:02}"
        }
    }
}

/// Props for [`DaySegment`].
#[derive(Props, Clone, PartialEq)]
pub struct DaySegmentProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Day spinbutton (`role="spinbutton"`).
#[component]
pub fn DaySegment(props: DaySegmentProps) -> Element {
    let mut ctx = use_context::<DatePickerCtx>();
    let d = *ctx.value.read();
    let max_d = CalendarDate::days_in_month(d.year, d.month);
    let is_disabled = (ctx.disabled)();
    rsx! {
        button {
            r#type: "button",
            role: "spinbutton",
            aria_label: "Day",
            aria_valuemin: "1",
            aria_valuemax: "{max_d}",
            aria_valuenow: "{d.day}",
            disabled: is_disabled,
            "data-slot": "date-segment-day",
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::ArrowUp) => {
                    evt.prevent_default();
                    ctx.update_date(d.add_days(1));
                }
                Key::Named(NamedKey::ArrowDown) => {
                    evt.prevent_default();
                    ctx.update_date(d.add_days(-1));
                }
                _ => {}
            },
            ..props.attributes,
            "{d.day:02}"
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

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label or icon.
    pub children: Element,
}

/// Button toggling the calendar popover.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<DatePickerCtx>();
    let is_open = (ctx.open)();
    let pid = ctx.popup_id.read().clone();
    rsx! {
        button {
            r#type: "button",
            aria_haspopup: "dialog",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            disabled: (ctx.disabled)(),
            "data-slot": "date-picker-trigger",
            onclick: move |_| ctx.set_open.call(!(ctx.open)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Popover`].
#[derive(Props, Clone, PartialEq)]
pub struct PopoverProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Embedded calendar content.
    pub children: Element,
}

/// Calendar dialog popover container (`role="dialog"`).
#[component]
pub fn Popover(props: PopoverProps) -> Element {
    let ctx = use_context::<DatePickerCtx>();
    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    rsx! {
        div {
            id: "{pid}",
            role: "dialog",
            aria_label: "Choose date",
            "data-slot": "date-picker-popover",
            "data-state": "open",
            ..props.attributes,
            {props.children}
        }
    }
}
