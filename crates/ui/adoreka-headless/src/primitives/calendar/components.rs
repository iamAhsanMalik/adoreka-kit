//! Compound RSX container and grid components for `calendar` primitives (`role="grid"`).

use std::collections::HashMap;

use dioxus::prelude::*;

use super::context::{CalendarCtx, CalendarHostBridge};
use super::date::{CalendarDate, DateRange};
use super::day::Day;
use crate::core::{data_flag, use_unique_id};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled selected date.
    #[props(default)]
    pub value: ReadSignal<Option<CalendarDate>>,
    /// Initially selected date.
    #[props(default)]
    pub default_value: Option<CalendarDate>,
    /// Initially displayed month.
    #[props(default)]
    pub default_view: Option<CalendarDate>,
    /// Earliest selectable date (inclusive).
    #[props(default)]
    pub min_date: Option<CalendarDate>,
    /// Latest selectable date (inclusive).
    #[props(default)]
    pub max_date: Option<CalendarDate>,
    /// Individual dates disabled from selection.
    #[props(default)]
    pub disabled_dates: ReadSignal<Vec<CalendarDate>>,
    /// Optional reference date marked with `data-today`.
    #[props(default)]
    pub today: Option<CalendarDate>,
    /// Disables date selection and month navigation.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when a day is selected.
    #[props(default)]
    pub on_value_change: Callback<CalendarDate>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Header`] and [`Grid`] elements.
    pub children: Element,
}

/// Single-date calendar container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let host_bridge = try_consume_context::<CalendarHostBridge>();
    let initial_selected = use_hook(|| {
        (*props.value.peek())
            .or(props.default_value)
            .or_else(|| host_bridge.and_then(|b| b.initial_date.call(())))
    });
    let initial_view = props.default_view.or(initial_selected).unwrap_or_default();
    let grid_id = use_unique_id();
    let view_date = use_signal(|| initial_view);
    let focused_date = use_signal(|| initial_selected.unwrap_or(initial_view));
    let selected = use_signal(|| initial_selected);
    let range = use_signal(|| None::<DateRange>);
    let empty_range = use_signal(|| None::<DateRange>);
    let mut min_sig = use_signal(|| props.min_date);
    let mut max_sig = use_signal(|| props.max_date);
    let mut today_sig = use_signal(|| props.today);
    let (min_prop, max_prop, today_prop) = (props.min_date, props.max_date, props.today);
    use_effect(use_reactive!(|(min_prop, max_prop, today_prop)| {
        if *min_sig.peek() != min_prop {
            min_sig.set(min_prop);
        }
        if *max_sig.peek() != max_prop {
            max_sig.set(max_prop);
        }
        if *today_sig.peek() != today_prop {
            today_sig.set(today_prop);
        }
    }));
    let pending_start = use_signal(|| None::<CalendarDate>);
    let mounted_days = use_hook(|| CopyValue::new(HashMap::new()));
    let pending_focus = use_signal(|| None::<CalendarDate>);
    use_context_provider(|| CalendarCtx {
        grid_id,
        view_date,
        focused_date,
        selected,
        controlled_value: props.value,
        range,
        controlled_range: ReadSignal::new(empty_range),
        pending_start,
        min_date: min_sig,
        max_date: max_sig,
        disabled_dates: props.disabled_dates,
        today: today_sig,
        is_range: false,
        disabled: props.disabled,
        on_select: props.on_value_change,
        on_range_change: Callback::default(),
        host_bridge,
        mounted_days,
        pending_focus,
    });
    rsx! {
        div {
            "data-slot": "calendar",
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Range`].
#[derive(Props, Clone, PartialEq)]
pub struct RangeProps {
    /// Controlled selected date range.
    #[props(default)]
    pub value: ReadSignal<Option<DateRange>>,
    /// Initially selected range.
    #[props(default)]
    pub default_value: Option<DateRange>,
    /// Initially displayed month.
    #[props(default)]
    pub default_view: Option<CalendarDate>,
    /// Earliest selectable date (inclusive).
    #[props(default)]
    pub min_date: Option<CalendarDate>,
    /// Latest selectable date (inclusive).
    #[props(default)]
    pub max_date: Option<CalendarDate>,
    /// Individual dates disabled from selection.
    #[props(default)]
    pub disabled_dates: ReadSignal<Vec<CalendarDate>>,
    /// Optional reference date marked with `data-today`.
    #[props(default)]
    pub today: Option<CalendarDate>,
    /// Disables selection.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when a start/end range is completed.
    #[props(default)]
    pub on_value_change: Callback<DateRange>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Header`] and [`Grid`] elements.
    pub children: Element,
}

/// Date-range calendar container.
#[component]
pub fn Range(props: RangeProps) -> Element {
    let host_bridge = try_consume_context::<CalendarHostBridge>();
    let initial_range = use_hook(|| {
        (*props.value.peek())
            .or(props.default_value)
            .or_else(|| host_bridge.and_then(|b| b.initial_range.call(())))
    });
    let initial_view =
        props.default_view.or_else(|| initial_range.map(|r| r.start)).unwrap_or_default();
    let grid_id = use_unique_id();
    let view_date = use_signal(|| initial_view);
    let focused_date = use_signal(|| initial_range.map_or(initial_view, |r| r.start));
    let selected = use_signal(|| None::<CalendarDate>);
    let empty_value = use_signal(|| None::<CalendarDate>);
    let range = use_signal(|| initial_range);
    let mut min_sig = use_signal(|| props.min_date);
    let mut max_sig = use_signal(|| props.max_date);
    let mut today_sig = use_signal(|| props.today);
    let (min_prop, max_prop, today_prop) = (props.min_date, props.max_date, props.today);
    use_effect(use_reactive!(|(min_prop, max_prop, today_prop)| {
        if *min_sig.peek() != min_prop {
            min_sig.set(min_prop);
        }
        if *max_sig.peek() != max_prop {
            max_sig.set(max_prop);
        }
        if *today_sig.peek() != today_prop {
            today_sig.set(today_prop);
        }
    }));
    let pending_start = use_signal(|| None::<CalendarDate>);
    let mounted_days = use_hook(|| CopyValue::new(HashMap::new()));
    let pending_focus = use_signal(|| None::<CalendarDate>);
    use_context_provider(|| CalendarCtx {
        grid_id,
        view_date,
        focused_date,
        selected,
        controlled_value: ReadSignal::new(empty_value),
        range,
        controlled_range: props.value,
        pending_start,
        min_date: min_sig,
        max_date: max_sig,
        disabled_dates: props.disabled_dates,
        today: today_sig,
        is_range: true,
        disabled: props.disabled,
        on_select: Callback::default(),
        on_range_change: props.on_value_change,
        host_bridge,
        mounted_days,
        pending_focus,
    });
    rsx! {
        div {
            "data-slot": "calendar",
            "data-mode": "range",
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Grid`].
#[derive(Props, Clone, PartialEq)]
pub struct GridProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Accessible calendar month table (`role="grid"`).
#[component]
pub fn Grid(props: GridProps) -> Element {
    const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
    let ctx = use_context::<CalendarCtx>();
    let view = *ctx.view_date.read();
    let weeks = view.month_grid_weeks();
    rsx! {
        table {
            role: "grid",
            aria_label: "{view.month_name()} {view.year}",
            "data-slot": "calendar-grid",
            ..props.attributes,
            thead {
                tr {
                    for wd in WEEKDAYS {
                        th { scope: "col", "data-slot": "calendar-weekday", "{wd}" }
                    }
                }
            }
            tbody {
                for (week_idx, week) in weeks.into_iter().enumerate() {
                    tr { key: "{week_idx}", role: "row",
                        for date in week {
                            Day { key: "{date.year}-{date.month}-{date.day}", date }
                        }
                    }
                }
            }
        }
    }
}
