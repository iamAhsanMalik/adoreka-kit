//! Segmented numeric spinbutton components for `date_picker` primitives.

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::context::{
    DateBound, DatePickerCtx, SegmentKind, apply_day_digit, apply_month_digit,
    apply_segment_backspace, apply_year_digit,
};
use crate::core::use_unique_id;
use crate::primitives::calendar::CalendarDate;

fn single_digit(key: &Key) -> Option<char> {
    match key {
        Key::Character(ch) if ch.len() == 1 => ch.chars().next().filter(char::is_ascii_digit),
        _ => None,
    }
}

fn use_segment_registration(
    mut ctx: DatePickerCtx,
    bound: DateBound,
    kind: SegmentKind,
) -> (Signal<String>, Callback<Rc<MountedData>>) {
    let seg_id = use_unique_id();
    let key = (bound, kind);
    use_effect(move || {
        let id = seg_id.read().clone();
        ctx.register_segment(key, id, None);
    });
    use_drop(move || {
        let id = seg_id.try_peek().ok().map(|s| s.clone()).unwrap_or_default();
        if !id.is_empty() {
            ctx.unregister_segment(key, &id);
        }
    });
    let on_mount = use_callback(move |node: Rc<MountedData>| {
        let id = seg_id.peek().clone();
        ctx.register_segment(key, id, Some(node));
    });
    (seg_id, on_mount)
}

fn handle_common_nav(
    ctx: &DatePickerCtx,
    key: (DateBound, SegmentKind),
    evt: &KeyboardEvent,
    buf: &mut Signal<String>,
) -> bool {
    match evt.key() {
        Key::Named(NamedKey::ArrowLeft) => {
            evt.prevent_default();
            buf.set(String::new());
            ctx.move_segment(key, -1);
            true
        }
        Key::Named(NamedKey::ArrowRight) => {
            evt.prevent_default();
            buf.set(String::new());
            ctx.move_segment(key, 1);
            true
        }
        _ => false,
    }
}

/// Props for [`YearSegment`].
#[derive(Props, Clone, PartialEq)]
pub struct YearSegmentProps {
    /// Selects start or end bound inside [`super::Range`].
    #[props(default)]
    pub bound: DateBound,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Year spinbutton (`role="spinbutton"`).
#[component]
pub fn YearSegment(props: YearSegmentProps) -> Element {
    let mut ctx = use_context::<DatePickerCtx>();
    let mut buf = use_signal(String::new);
    let (seg_id, on_mount) = use_segment_registration(ctx, props.bound, SegmentKind::Year);
    let id = seg_id.read().clone();
    let d = ctx.effective_date(props.bound);
    let is_disabled = (ctx.disabled)();
    let bound_attr = if props.bound == DateBound::End { "end" } else { "start" };
    let key = (props.bound, SegmentKind::Year);
    let display = {
        let b = buf.read();
        if b.is_empty() { format!("{:04}", d.year) } else { b.clone() }
    };
    rsx! {
        button {
            id: "{id}",
            r#type: "button",
            role: "spinbutton",
            aria_label: "Year",
            aria_valuemin: "1",
            aria_valuemax: "9999",
            aria_valuenow: "{d.year}",
            disabled: is_disabled,
            "data-slot": "date-segment-year",
            "data-bound": bound_attr,
            onmounted: move |evt| on_mount.call(evt.data()),
            onblur: move |_| {
                let pending = buf.take();
                if let Ok(y) = pending.parse::<i32>()
                    && (1..=9999).contains(&y)
                {
                    let cur = ctx.peek_date(props.bound);
                    ctx.update_bound(props.bound, CalendarDate::new(y, cur.month, cur.day));
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if (ctx.disabled)() || handle_common_nav(&ctx, key, &evt, &mut buf) {
                    return;
                }
                let cur = ctx.peek_date(props.bound);
                match evt.key() {
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        buf.set(String::new());
                        ctx.update_bound(props.bound, CalendarDate::new(cur.year + 1, cur.month, cur.day));
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        buf.set(String::new());
                        ctx.update_bound(props.bound, CalendarDate::new((cur.year - 1).max(1), cur.month, cur.day));
                    }
                    Key::Named(NamedKey::Backspace) => {
                        evt.prevent_default();
                        let (next_buf, next_date) = apply_segment_backspace(SegmentKind::Year, &buf.peek(), cur);
                        buf.set(next_buf);
                        ctx.update_bound(props.bound, next_date);
                    }
                    ref k if single_digit(k).is_some() => {
                        if let Some(digit) = single_digit(k) {
                            evt.prevent_default();
                            let (next_buf, next_date, advance) = apply_year_digit(&buf.peek(), digit, cur);
                            buf.set(next_buf);
                            if next_date != cur {
                                ctx.update_bound(props.bound, next_date);
                            }
                            if advance {
                                ctx.move_segment(key, 1);
                            }
                        }
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            "{display}"
        }
    }
}

/// Props for [`MonthSegment`].
#[derive(Props, Clone, PartialEq)]
pub struct MonthSegmentProps {
    /// Selects start or end bound inside [`super::Range`].
    #[props(default)]
    pub bound: DateBound,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Month spinbutton (`role="spinbutton"`).
#[component]
pub fn MonthSegment(props: MonthSegmentProps) -> Element {
    let mut ctx = use_context::<DatePickerCtx>();
    let mut buf = use_signal(String::new);
    let (seg_id, on_mount) = use_segment_registration(ctx, props.bound, SegmentKind::Month);
    let id = seg_id.read().clone();
    let d = ctx.effective_date(props.bound);
    let is_disabled = (ctx.disabled)();
    let bound_attr = if props.bound == DateBound::End { "end" } else { "start" };
    let key = (props.bound, SegmentKind::Month);
    rsx! {
        button {
            id: "{id}",
            r#type: "button",
            role: "spinbutton",
            aria_label: "Month",
            aria_valuemin: "1",
            aria_valuemax: "12",
            aria_valuenow: "{d.month}",
            disabled: is_disabled,
            "data-slot": "date-segment-month",
            "data-bound": bound_attr,
            onmounted: move |evt| on_mount.call(evt.data()),
            onblur: move |_| buf.set(String::new()),
            onkeydown: move |evt: KeyboardEvent| {
                if (ctx.disabled)() || handle_common_nav(&ctx, key, &evt, &mut buf) {
                    return;
                }
                let cur = ctx.peek_date(props.bound);
                match evt.key() {
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        buf.set(String::new());
                        ctx.update_bound(props.bound, cur.add_months(1));
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        buf.set(String::new());
                        ctx.update_bound(props.bound, cur.add_months(-1));
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        buf.set(String::new());
                        ctx.update_bound(props.bound, CalendarDate::new(cur.year, 1, cur.day));
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        buf.set(String::new());
                        ctx.update_bound(props.bound, CalendarDate::new(cur.year, 12, cur.day));
                    }
                    Key::Named(NamedKey::Backspace) => {
                        evt.prevent_default();
                        let (next_buf, next_date) = apply_segment_backspace(SegmentKind::Month, &buf.peek(), cur);
                        buf.set(next_buf);
                        ctx.update_bound(props.bound, next_date);
                    }
                    ref k if single_digit(k).is_some() => {
                        if let Some(digit) = single_digit(k) {
                            evt.prevent_default();
                            let (next_buf, next_date, advance) = apply_month_digit(&buf.peek(), digit, cur);
                            buf.set(next_buf);
                            ctx.update_bound(props.bound, next_date);
                            if advance {
                                ctx.move_segment(key, 1);
                            }
                        }
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            "{d.month:02}"
        }
    }
}

/// Props for [`DaySegment`].
#[derive(Props, Clone, PartialEq)]
pub struct DaySegmentProps {
    /// Selects start or end bound inside [`super::Range`].
    #[props(default)]
    pub bound: DateBound,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Day spinbutton (`role="spinbutton"`).
#[component]
pub fn DaySegment(props: DaySegmentProps) -> Element {
    let mut ctx = use_context::<DatePickerCtx>();
    let mut buf = use_signal(String::new);
    let (seg_id, on_mount) = use_segment_registration(ctx, props.bound, SegmentKind::Day);
    let id = seg_id.read().clone();
    let d = ctx.effective_date(props.bound);
    let max_d = CalendarDate::days_in_month(d.year, d.month);
    let is_disabled = (ctx.disabled)();
    let bound_attr = if props.bound == DateBound::End { "end" } else { "start" };
    let key = (props.bound, SegmentKind::Day);
    rsx! {
        button {
            id: "{id}",
            r#type: "button",
            role: "spinbutton",
            aria_label: "Day",
            aria_valuemin: "1",
            aria_valuemax: "{max_d}",
            aria_valuenow: "{d.day}",
            disabled: is_disabled,
            "data-slot": "date-segment-day",
            "data-bound": bound_attr,
            onmounted: move |evt| on_mount.call(evt.data()),
            onblur: move |_| buf.set(String::new()),
            onkeydown: move |evt: KeyboardEvent| {
                if (ctx.disabled)() || handle_common_nav(&ctx, key, &evt, &mut buf) {
                    return;
                }
                let cur = ctx.peek_date(props.bound);
                let max_day = CalendarDate::days_in_month(cur.year, cur.month);
                match evt.key() {
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        buf.set(String::new());
                        ctx.update_bound(props.bound, cur.add_days(1));
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        buf.set(String::new());
                        ctx.update_bound(props.bound, cur.add_days(-1));
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        buf.set(String::new());
                        ctx.update_bound(props.bound, CalendarDate::new(cur.year, cur.month, 1));
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        buf.set(String::new());
                        ctx.update_bound(props.bound, CalendarDate::new(cur.year, cur.month, max_day));
                    }
                    Key::Named(NamedKey::Backspace) => {
                        evt.prevent_default();
                        let (next_buf, next_date) = apply_segment_backspace(SegmentKind::Day, &buf.peek(), cur);
                        buf.set(next_buf);
                        ctx.update_bound(props.bound, next_date);
                    }
                    ref k if single_digit(k).is_some() => {
                        if let Some(digit) = single_digit(k) {
                            evt.prevent_default();
                            let (next_buf, next_date, advance) = apply_day_digit(&buf.peek(), digit, cur);
                            buf.set(next_buf);
                            ctx.update_bound(props.bound, next_date);
                            if advance {
                                ctx.move_segment(key, 1);
                            }
                        }
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            "{d.day:02}"
        }
    }
}
