//! Individual keyboard-navigable calendar day cell component (`role="gridcell"`).

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::context::CalendarCtx;
use super::date::CalendarDate;
use crate::core::{aria_bool, data_flag, dom};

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

fn nav_target_for_key(date: CalendarDate, evt: &KeyboardEvent) -> Option<(CalendarDate, i64)> {
    let shift = evt.modifiers().shift();
    match evt.key() {
        Key::Named(NamedKey::ArrowLeft) if shift => Some((date.add_months(-1), -1)),
        Key::Named(NamedKey::ArrowRight) if shift => Some((date.add_months(1), 1)),
        Key::Named(NamedKey::ArrowLeft) => Some((date.add_days(-1), -1)),
        Key::Named(NamedKey::ArrowRight) => Some((date.add_days(1), 1)),
        Key::Named(NamedKey::ArrowUp) => Some((date.add_days(-7), -1)),
        Key::Named(NamedKey::ArrowDown) => Some((date.add_days(7), 1)),
        Key::Named(NamedKey::PageUp) if shift => Some((date.add_months(-12), -1)),
        Key::Named(NamedKey::PageDown) if shift => Some((date.add_months(12), 1)),
        Key::Named(NamedKey::PageUp) => Some((date.add_months(-1), -1)),
        Key::Named(NamedKey::PageDown) => Some((date.add_months(1), 1)),
        Key::Named(NamedKey::Home) => Some((CalendarDate::new(date.year, date.month, 1), 1)),
        Key::Named(NamedKey::End) => {
            let last = CalendarDate::days_in_month(date.year, date.month);
            Some((CalendarDate::new(date.year, date.month, last), -1))
        }
        _ => None,
    }
}

/// Individual selectable calendar day button (`role="gridcell"`, `aria-selected`, roving focus).
#[component]
pub fn Day(props: DayProps) -> Element {
    let mut ctx = use_context::<CalendarCtx>();
    let mut last_mounted = use_hook(|| CopyValue::new(None::<(CalendarDate, Rc<MountedData>)>));
    use_drop(move || {
        let entry = last_mounted.try_write().ok().and_then(|mut g| g.take());
        if let Some((prev_date, prev_node)) = entry
            && let Ok(mut map) = ctx.mounted_days.try_write()
            && map.get(&prev_date).is_some_and(|cur| Rc::ptr_eq(cur, &prev_node))
        {
            map.remove(&prev_date);
        }
    });

    let view = *ctx.view_date.read();
    let is_selected = ctx.is_selected(props.date);
    let in_range = ctx.in_range(props.date);
    let (is_start, is_end, is_between) = ctx.range_flags(props.date);
    let outside = props.date.month != view.month;
    let month_attr = month_relation(props.date, view);
    let is_disabled = ctx.is_date_disabled(props.date);
    let is_today = *ctx.today.read() == Some(props.date);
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
                aria_current: is_today.then_some("date"),
                "data-date": "{iso}",
                "data-month": month_attr,
                "data-today": data_flag(is_today),
                disabled: is_disabled,
                "data-slot": "calendar-day",
                "data-disabled": data_flag(is_disabled),
                "data-outside-month": data_flag(outside),
                "data-selected": data_flag(is_selected),
                "data-in-range": data_flag(in_range),
                "data-selection-start": data_flag(is_start),
                "data-selection-end": data_flag(is_end),
                "data-selection-between": data_flag(is_between),
                onmounted: move |evt| {
                    let data = evt.data();
                    if let Ok(mut map) = ctx.mounted_days.try_write() {
                        map.insert(props.date, data.clone());
                    }
                    last_mounted.set(Some((props.date, data.clone())));
                    if *ctx.pending_focus.peek() == Some(props.date) {
                        ctx.pending_focus.set(None);
                        dom::focus_mounted(Some(data), &ctx.day_id(props.date));
                    }
                },
                onfocus: move |_| ctx.focused_date.set(props.date),
                onclick: move |_| ctx.select_day(props.date),
                onkeydown: move |evt: KeyboardEvent| {
                    if evt.key() == Key::Named(NamedKey::Escape) {
                        ctx.cancel_pending_range();
                        return;
                    }
                    if let Some((next, dir)) = nav_target_for_key(props.date, &evt) {
                        evt.prevent_default();
                        ctx.move_focus_dir(next, dir);
                    }
                },
                ..props.attributes,
                "{props.date.day}"
            }
        }
    }
}
