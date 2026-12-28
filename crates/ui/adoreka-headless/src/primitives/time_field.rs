//! Accessible segmented time input primitives (`TimeValue`, `role="spinbutton"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{RovingState, data_flag, use_controlled, use_roving_state};

const PERIOD_SLOT: usize = 3;

/// Wall-clock time value with wrapping arithmetic helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimeValue {
    /// Hour in 24-hour format (`0..=23`).
    pub hour: u8,
    /// Minute (`0..=59`).
    pub minute: u8,
    /// Second (`0..=59`).
    pub second: u8,
}

const fn wrap_add(val: u8, delta: i8, modulus: i16) -> u8 {
    // rem_euclid guarantees 0..modulus which fits in u8 for 24 and 60.
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
    {
        (val as i16 + delta as i16).rem_euclid(modulus) as u8
    }
}

impl TimeValue {
    /// Creates a normalized [`TimeValue`].
    pub const fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self { hour: hour % 24, minute: minute % 60, second: second % 60 }
    }
    /// Normalizes out-of-range fields modulo `24`, `60`, and `60`.
    #[must_use]
    pub const fn normalize(self) -> Self {
        Self::new(self.hour, self.minute, self.second)
    }
    /// Returns the 12-hour clock representation (`1..=12`).
    pub const fn hour_12(self) -> u8 {
        if self.hour.is_multiple_of(12) { 12 } else { self.hour % 12 }
    }
    /// Returns `true` when `hour >= 12` (PM).
    pub const fn is_pm(self) -> bool {
        self.hour >= 12
    }
    /// Adds `delta` hours wrapping modulo 24.
    #[must_use]
    pub const fn add_hours(self, delta: i8) -> Self {
        let base = self.normalize();
        Self { hour: wrap_add(base.hour, delta, 24), ..base }
    }
    /// Adds `delta` minutes wrapping modulo 60.
    #[must_use]
    pub const fn add_minutes(self, delta: i8) -> Self {
        let base = self.normalize();
        Self { minute: wrap_add(base.minute, delta, 60), ..base }
    }
    /// Adds `delta` seconds wrapping modulo 60.
    #[must_use]
    pub const fn add_seconds(self, delta: i8) -> Self {
        let base = self.normalize();
        Self { second: wrap_add(base.second, delta, 60), ..base }
    }
    /// Switches AM to PM or PM to AM by toggling 12 hours.
    #[must_use]
    pub const fn toggle_period(self) -> Self {
        let base = self.normalize();
        Self { hour: (base.hour + 12) % 24, ..base }
    }
}

/// Editable component segment inside a [`Root`] time field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeSegmentKind {
    /// Hour segment.
    Hour,
    /// Minute segment.
    Minute,
    /// Second segment.
    Second,
}

impl TimeSegmentKind {
    const fn slot_index(self) -> usize {
        match self {
            Self::Hour => 0,
            Self::Minute => 1,
            Self::Second => 2,
        }
    }
}

fn apply_segment_digit(
    time: TimeValue,
    kind: TimeSegmentKind,
    hour_12: bool,
    prev: Option<u8>,
    digit: u8,
) -> (TimeValue, Option<u8>) {
    let (b, d) = (time.normalize(), digit % 10);
    let combined = prev.map_or(d, |p| p.saturating_mul(10).saturating_add(d));
    if kind == TimeSegmentKind::Hour && hour_12 {
        let (h12, buf) = if (1..=12).contains(&combined) {
            (combined, if prev.is_some() || d > 1 { None } else { Some(d) })
        } else if prev.is_some() && combined == 0 {
            (12, None)
        } else if d == 0 {
            return (b, Some(0));
        } else {
            (d, if d > 1 { None } else { Some(d) })
        };
        let h24 = (h12 % 12) + if b.is_pm() { 12 } else { 0 };
        return (TimeValue::new(h24, b.minute, b.second), buf);
    }
    let (max_val, cap) = if kind == TimeSegmentKind::Hour { (23, 2) } else { (59, 5) };
    let (val, buf) = (
        if combined <= max_val { combined } else { d },
        if prev.is_some() || d > cap { None } else { Some(d) },
    );
    let next = match kind {
        TimeSegmentKind::Hour => TimeValue::new(val, b.minute, b.second),
        TimeSegmentKind::Minute => TimeValue::new(b.hour, val, b.second),
        TimeSegmentKind::Second => TimeValue::new(b.hour, b.minute, val),
    };
    (next, buf)
}

#[derive(Clone, Copy)]
struct TimeFieldCtx {
    value: Memo<TimeValue>,
    set_value: Callback<TimeValue>,
    hour_12_mode: Signal<bool>,
    disabled: ReadSignal<bool>,
    roving: RovingState,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled time value.
    pub value: ReadSignal<Option<TimeValue>>,
    /// Initial time when uncontrolled.
    #[props(default)]
    pub default_value: TimeValue,
    /// Displays hours in 12-hour format when `true`.
    #[props(default = false)]
    pub hour_12: bool,
    /// Disables all segments.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when the time changes.
    #[props(default)]
    pub on_value_change: Callback<TimeValue>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Segment`], [`Separator`], and [`Period`] elements.
    pub children: Element,
}

/// Top-level time field group container (`role="group"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let h12_prop = props.hour_12;
    let mut hour_12_mode = use_signal(|| h12_prop);
    use_effect(use_reactive!(|(h12_prop,)| {
        if *hour_12_mode.peek() != h12_prop {
            hour_12_mode.set(h12_prop);
        }
    }));
    let (raw_val, raw_set) =
        use_controlled(props.value, props.default_value.normalize(), props.on_value_change);
    let value = use_memo(move || raw_val().normalize());
    let set_value = use_callback(move |next: TimeValue| raw_set.call(next.normalize()));
    let roving = use_roving_state(0);
    use_context_provider(|| TimeFieldCtx {
        value,
        set_value,
        hour_12_mode,
        disabled: props.disabled,
        roving,
    });
    rsx! {
        div { role: "group", "data-slot": "time-field", "data-disabled": data_flag((props.disabled)()), ..props.attributes, {props.children} }
    }
}

/// Props for [`Segment`].
#[derive(Props, Clone, PartialEq)]
pub struct SegmentProps {
    /// Which unit this spinbutton edits.
    pub kind: TimeSegmentKind,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

fn handle_segment_key(
    ctx: &TimeFieldCtx,
    kind: TimeSegmentKind,
    mut buf: Signal<Option<u8>>,
    evt: &KeyboardEvent,
) {
    if (ctx.disabled)() {
        return;
    }
    let (t, slot) = ((ctx.value)(), kind.slot_index());
    match evt.key() {
        Key::Named(k @ (NamedKey::ArrowUp | NamedKey::ArrowDown)) => {
            evt.prevent_default();
            buf.set(None);
            let d = if k == NamedKey::ArrowUp { 1 } else { -1 };
            let next = match kind {
                TimeSegmentKind::Hour => t.add_hours(d),
                TimeSegmentKind::Minute => t.add_minutes(d),
                TimeSegmentKind::Second => t.add_seconds(d),
            };
            ctx.set_value.call(next);
        }
        Key::Named(k @ (NamedKey::ArrowLeft | NamedKey::ArrowRight)) => {
            evt.prevent_default();
            buf.set(None);
            ctx.roving.focus_move(slot, if k == NamedKey::ArrowRight { 1 } else { -1 }, false);
        }
        Key::Character(ref ch) if ch.len() == 1 => {
            if let Some(d) = ch.chars().next().and_then(|c| c.to_digit(10)) {
                evt.prevent_default();
                // to_digit(10) always yields 0..=9.
                #[allow(clippy::cast_possible_truncation)]
                let (next, nbuf) =
                    apply_segment_digit(t, kind, *ctx.hour_12_mode.peek(), *buf.peek(), d as u8);
                buf.set(nbuf);
                ctx.set_value.call(next);
            }
        }
        _ => {}
    }
}

/// Keyboard-adjustable time segment (`role="spinbutton"`).
#[component]
pub fn Segment(props: SegmentProps) -> Element {
    let ctx = use_context::<TimeFieldCtx>();
    let (t, is_disabled, h12) = ((ctx.value)(), (ctx.disabled)(), *ctx.hour_12_mode.read());
    let slot = props.kind.slot_index();
    let seg_id = ctx.roving.item_id(slot);
    ctx.roving.register(slot, seg_id.clone(), is_disabled);
    let mut digit_buf = use_signal(|| None::<u8>);
    let (label, min, max, cur) = match props.kind {
        TimeSegmentKind::Hour if h12 => ("Hour", 1, 12, t.hour_12()),
        TimeSegmentKind::Hour => ("Hour", 0, 23, t.hour),
        TimeSegmentKind::Minute => ("Minute", 0, 59, t.minute),
        TimeSegmentKind::Second => ("Second", 0, 59, t.second),
    };
    rsx! {
        button {
            id: "{seg_id}", r#type: "button", role: "spinbutton", aria_label: "{label}",
            aria_valuemin: "{min}", aria_valuemax: "{max}", aria_valuenow: "{cur}",
            disabled: is_disabled, "data-slot": "time-segment",
            onmounted: move |evt| ctx.roving.register_mounted(slot, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(slot),
            onblur: move |_| digit_buf.set(None),
            onkeydown: move |evt| handle_segment_key(&ctx, props.kind, digit_buf, &evt),
            ..props.attributes, "{cur:02}"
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

/// Decorative colon separator between time segments (`aria-hidden="true"`).
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    rsx! { span { aria_hidden: "true", "data-slot": "time-separator", ..props.attributes, ":" } }
}

/// Props for [`Period`].
#[derive(Props, Clone, PartialEq)]
pub struct PeriodProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

fn handle_period_key(ctx: &TimeFieldCtx, evt: &KeyboardEvent) {
    if (ctx.disabled)() {
        return;
    }
    let cur = (ctx.value)();
    let next = match evt.key() {
        Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown) => Some(cur.toggle_period()),
        Key::Named(k @ (NamedKey::ArrowLeft | NamedKey::ArrowRight)) => {
            evt.prevent_default();
            ctx.roving.focus_move(
                PERIOD_SLOT,
                if k == NamedKey::ArrowRight { 1 } else { -1 },
                false,
            );
            return;
        }
        Key::Character(ref c) if c.eq_ignore_ascii_case("a") => {
            Some(if cur.is_pm() { cur.toggle_period() } else { cur })
        }
        Key::Character(ref c) if c.eq_ignore_ascii_case("p") => {
            Some(if cur.is_pm() { cur } else { cur.toggle_period() })
        }
        _ => None,
    };
    if let Some(val) = next {
        evt.prevent_default();
        if val != cur {
            ctx.set_value.call(val);
        }
    }
}

/// AM/PM period toggle button for 12-hour time fields.
#[component]
pub fn Period(props: PeriodProps) -> Element {
    let ctx = use_context::<TimeFieldCtx>();
    let (t, is_disabled) = ((ctx.value)(), (ctx.disabled)());
    let pid = ctx.roving.item_id(PERIOD_SLOT);
    ctx.roving.register(PERIOD_SLOT, pid.clone(), is_disabled);
    rsx! {
        button {
            id: "{pid}", r#type: "button", aria_label: "AM or PM", disabled: is_disabled,
            "data-slot": "time-period",
            onmounted: move |evt| ctx.roving.register_mounted(PERIOD_SLOT, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(PERIOD_SLOT),
            onclick: move |_| if !(ctx.disabled)() { ctx.set_value.call((ctx.value)().toggle_period()); },
            onkeydown: move |evt| handle_period_key(&ctx, &evt),
            ..props.attributes,
            if t.is_pm() { "PM" } else { "AM" }
        }
    }
}
