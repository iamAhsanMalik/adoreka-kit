//! Compound RSX components for `calendar` primitives (`role="grid"`, `role="gridcell"`).

use dioxus::prelude::*;

use super::context::CalendarCtx;
use super::date::{CalendarDate, DateRange};
use crate::core::{aria_bool, data_flag};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Initially selected date.
    #[props(default)]
    pub default_value: Option<CalendarDate>,
    /// Initially displayed month.
    #[props(default)]
    pub default_view: Option<CalendarDate>,
    /// Disables date selection and month navigation.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when a day is selected.
    #[props(default)]
    pub on_value_change: Callback<CalendarDate>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Header`] and [`Grid`] elements.
    pub children: Element,
}

/// Single-date calendar container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let initial_view = props.default_view.or(props.default_value).unwrap_or_default();
    let view_date = use_signal(|| initial_view);
    let selected = use_signal(|| props.default_value);
    let range = use_signal(|| None::<DateRange>);
    let pending_start = use_signal(|| None::<CalendarDate>);
    use_context_provider(|| CalendarCtx {
        view_date,
        selected,
        range,
        pending_start,
        is_range: false,
        disabled: props.disabled,
        on_select: props.on_value_change,
        on_range_change: Callback::default(),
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
    /// Initially selected range.
    #[props(default)]
    pub default_value: Option<DateRange>,
    /// Initially displayed month.
    #[props(default)]
    pub default_view: Option<CalendarDate>,
    /// Disables selection.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when a start/end range is completed.
    #[props(default)]
    pub on_value_change: Callback<DateRange>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Header`] and [`Grid`] elements.
    pub children: Element,
}

/// Date-range calendar container.
#[component]
pub fn Range(props: RangeProps) -> Element {
    let initial_view =
        props.default_view.or_else(|| props.default_value.map(|r| r.start)).unwrap_or_default();
    let view_date = use_signal(|| initial_view);
    let selected = use_signal(|| None::<CalendarDate>);
    let range = use_signal(|| props.default_value);
    let pending_start = use_signal(|| None::<CalendarDate>);
    use_context_provider(|| CalendarCtx {
        view_date,
        selected,
        range,
        pending_start,
        is_range: true,
        disabled: props.disabled,
        on_select: Callback::default(),
        on_range_change: props.on_value_change,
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

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header children ([`MonthTitle`], [`Navigation`]).
    pub children: Element,
}

/// Calendar header row.
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! { div { "data-slot": "calendar-header", ..props.attributes, {props.children} } }
}

/// Props for [`Navigation`].
#[derive(Props, Clone, PartialEq)]
pub struct NavigationProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Month navigation buttons.
    pub children: Element,
}

/// Navigation button container.
#[component]
pub fn Navigation(props: NavigationProps) -> Element {
    rsx! { div { "data-slot": "calendar-nav", ..props.attributes, {props.children} } }
}

/// Props for [`PreviousMonthButton`].
#[derive(Props, Clone, PartialEq)]
pub struct PreviousMonthButtonProps {
    /// Accessible button label.
    #[props(default = "Previous month".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Moves the active calendar view one month backward.
#[component]
pub fn PreviousMonthButton(props: PreviousMonthButtonProps) -> Element {
    let mut ctx = use_context::<CalendarCtx>();
    let is_disabled = (ctx.disabled)();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            disabled: is_disabled,
            "data-slot": "calendar-prev",
            onclick: move |_| {
                if !is_disabled {
                    let cur = *ctx.view_date.read();
                    ctx.view_date.set(cur.add_months(-1));
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`NextMonthButton`].
#[derive(Props, Clone, PartialEq)]
pub struct NextMonthButtonProps {
    /// Accessible button label.
    #[props(default = "Next month".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Moves the active calendar view one month forward.
#[component]
pub fn NextMonthButton(props: NextMonthButtonProps) -> Element {
    let mut ctx = use_context::<CalendarCtx>();
    let is_disabled = (ctx.disabled)();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            disabled: is_disabled,
            "data-slot": "calendar-next",
            onclick: move |_| {
                if !is_disabled {
                    let cur = *ctx.view_date.read();
                    ctx.view_date.set(cur.add_months(1));
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`MonthTitle`].
#[derive(Props, Clone, PartialEq)]
pub struct MonthTitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Live-announced month and year heading (`aria-live="polite"`).
#[component]
pub fn MonthTitle(props: MonthTitleProps) -> Element {
    let ctx = use_context::<CalendarCtx>();
    let view = *ctx.view_date.read();
    rsx! {
        div {
            aria_live: "polite",
            "data-slot": "calendar-title",
            ..props.attributes,
            "{view.month_name()} {view.year}"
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
                for week in weeks {
                    tr { role: "row",
                        for date in week {
                            Day { date }
                        }
                    }
                }
            }
        }
    }
}

/// Props for [`Day`].
#[derive(Props, Clone, PartialEq)]
pub struct DayProps {
    /// Calendar date represented by this cell button.
    pub date: CalendarDate,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Individual selectable calendar day button (`role="gridcell"`, `aria-selected`).
#[component]
pub fn Day(props: DayProps) -> Element {
    let mut ctx = use_context::<CalendarCtx>();
    let view = *ctx.view_date.read();
    let is_selected = ctx.is_selected(props.date);
    let in_range = ctx.in_range(props.date);
    let outside = props.date.month != view.month;
    let is_disabled = (ctx.disabled)();
    let iso = props.date.format_iso();
    let accessible_label =
        format!("{} {} {}", props.date.day, props.date.month_name(), props.date.year);

    rsx! {
        td {
            role: "gridcell",
            aria_selected: aria_bool(is_selected),
            button {
                r#type: "button",
                aria_label: "{accessible_label}",
                "data-date": "{iso}",
                disabled: is_disabled,
                "data-slot": "calendar-day",
                "data-outside-month": data_flag(outside),
                "data-selected": data_flag(is_selected),
                "data-in-range": data_flag(in_range),
                onclick: move |_| ctx.select_day(props.date),
                ..props.attributes,
                "{props.date.day}"
            }
        }
    }
}
