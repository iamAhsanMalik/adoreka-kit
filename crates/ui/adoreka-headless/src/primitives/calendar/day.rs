//! Individual keyboard-navigable calendar day cell component (`role="gridcell"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::CalendarCtx;
use super::date::CalendarDate;
use crate::core::{aria_bool, data_flag};

/// Props for [`Day`].
#[derive(Props, Clone, PartialEq)]
pub struct DayProps {
    /// Calendar date represented by this cell button.
    pub date: CalendarDate,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

fn month_relation(date: CalendarDate, view: CalendarDate) -> &'static str {
    let cell_ym = (date.year, date.month);
    let view_ym = (view.year, view.month);
    match cell_ym.cmp(&view_ym) {
        std::cmp::Ordering::Less => "last",
        std::cmp::Ordering::Greater => "next",
        std::cmp::Ordering::Equal => "current",
    }
}

/// Individual selectable calendar day button (`role="gridcell"`, `aria-selected`, roving focus).
#[component]
pub fn Day(props: DayProps) -> Element {
    let mut ctx = use_context::<CalendarCtx>();
    let view = *ctx.view_date.read();
    let is_selected = ctx.is_selected(props.date);
    let in_range = ctx.in_range(props.date);
    let (is_start, is_end, is_between) = ctx.range_flags(props.date);
    let outside = props.date.month != view.month;
    let month_attr = month_relation(props.date, view);
    let is_disabled = (ctx.disabled)();
    let is_focused = *ctx.focused_date.read() == props.date;
    let tab_index = if is_focused { "0" } else { "-1" };
    let iso = props.date.format_iso();
    let id = ctx.day_id(props.date);
    let accessible_label =
        format!("{} {} {}", props.date.day, props.date.month_name(), props.date.year);

    rsx! {
        td {
            role: "gridcell",
            aria_selected: aria_bool(is_selected),
            button {
                id: "{id}",
                r#type: "button",
                tabindex: tab_index,
                aria_label: "{accessible_label}",
                "data-date": "{iso}",
                "data-month": month_attr,
                disabled: is_disabled,
                "data-slot": "calendar-day",
                "data-disabled": data_flag(is_disabled),
                "data-outside-month": data_flag(outside),
                "data-selected": data_flag(is_selected),
                "data-in-range": data_flag(in_range),
                "data-selection-start": data_flag(is_start),
                "data-selection-end": data_flag(is_end),
                "data-selection-between": data_flag(is_between),
                onfocus: move |_| ctx.focused_date.set(props.date),
                onclick: move |_| ctx.select_day(props.date),
                onkeydown: move |evt: KeyboardEvent| {
                    let target = match evt.key() {
                        Key::Named(NamedKey::ArrowLeft) => Some(props.date.add_days(-1)),
                        Key::Named(NamedKey::ArrowRight) => Some(props.date.add_days(1)),
                        Key::Named(NamedKey::ArrowUp) => Some(props.date.add_days(-7)),
                        Key::Named(NamedKey::ArrowDown) => Some(props.date.add_days(7)),
                        Key::Named(NamedKey::PageUp) => Some(props.date.add_months(-1)),
                        Key::Named(NamedKey::PageDown) => Some(props.date.add_months(1)),
                        Key::Named(NamedKey::Home) => {
                            Some(CalendarDate::new(props.date.year, props.date.month, 1))
                        }
                        Key::Named(NamedKey::End) => {
                            let last = CalendarDate::days_in_month(props.date.year, props.date.month);
                            Some(CalendarDate::new(props.date.year, props.date.month, last))
                        }
                        Key::Named(NamedKey::Escape) => {
                            ctx.cancel_pending_range();
                            None
                        }
                        _ => None,
                    };
                    if let Some(next) = target {
                        evt.prevent_default();
                        ctx.move_focus(next);
                    }
                },
                ..props.attributes,
                "{props.date.day}"
            }
        }
    }
}
