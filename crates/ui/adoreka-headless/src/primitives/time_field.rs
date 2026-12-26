//! Accessible segmented time input primitives (`TimeValue`, `role="spinbutton"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{data_flag, use_controlled};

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

impl TimeValue {
    /// Creates a clamped [`TimeValue`].
    pub const fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self { hour: hour % 24, minute: minute % 60, second: second % 60 }
    }

    /// Returns the 12-hour clock representation (`1..=12`).
    pub const fn hour_12(self) -> u8 {
        match self.hour % 12 {
            0 => 12,
            h => h,
        }
    }

    /// Returns `true` when `hour >= 12` (PM).
    pub const fn is_pm(self) -> bool {
        self.hour >= 12
    }

    /// Adds `delta` hours wrapping modulo 24.
    #[must_use]
    pub const fn add_hours(self, delta: i8) -> Self {
        let h = (self.hour as i16 + delta as i16).rem_euclid(24) as u8;
        Self { hour: h, ..self }
    }

    /// Adds `delta` minutes wrapping modulo 60.
    #[must_use]
    pub const fn add_minutes(self, delta: i8) -> Self {
        let m = (self.minute as i16 + delta as i16).rem_euclid(60) as u8;
        Self { minute: m, ..self }
    }

    /// Adds `delta` seconds wrapping modulo 60.
    #[must_use]
    pub const fn add_seconds(self, delta: i8) -> Self {
        let s = (self.second as i16 + delta as i16).rem_euclid(60) as u8;
        Self { second: s, ..self }
    }

    /// Switches AM to PM or PM to AM by toggling 12 hours.
    #[must_use]
    pub const fn toggle_period(self) -> Self {
        Self { hour: (self.hour + 12) % 24, ..self }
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

#[derive(Clone, Copy)]
struct TimeFieldCtx {
    value: Memo<TimeValue>,
    set_value: Callback<TimeValue>,
    hour_12_mode: bool,
    disabled: ReadSignal<bool>,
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
    let (value, set_value) =
        use_controlled(props.value, props.default_value, props.on_value_change);
    use_context_provider(|| TimeFieldCtx {
        value,
        set_value,
        hour_12_mode: props.hour_12,
        disabled: props.disabled,
    });

    rsx! {
        div {
            role: "group",
            "data-slot": "time-field",
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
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

/// Keyboard-adjustable time segment (`role="spinbutton"`).
#[component]
pub fn Segment(props: SegmentProps) -> Element {
    let ctx = use_context::<TimeFieldCtx>();
    let t = (ctx.value)();
    let is_disabled = (ctx.disabled)();
    let (label, min, max, cur) = match props.kind {
        TimeSegmentKind::Hour if ctx.hour_12_mode => ("Hour", 1, 12, t.hour_12()),
        TimeSegmentKind::Hour => ("Hour", 0, 23, t.hour),
        TimeSegmentKind::Minute => ("Minute", 0, 59, t.minute),
        TimeSegmentKind::Second => ("Second", 0, 59, t.second),
    };

    rsx! {
        button {
            r#type: "button",
            role: "spinbutton",
            aria_label: "{label}",
            aria_valuemin: "{min}",
            aria_valuemax: "{max}",
            aria_valuenow: "{cur}",
            disabled: is_disabled,
            "data-slot": "time-segment",
            onkeydown: move |evt: KeyboardEvent| {
                if is_disabled {
                    return;
                }
                let delta = match evt.key() {
                    Key::Named(NamedKey::ArrowUp) => 1i8,
                    Key::Named(NamedKey::ArrowDown) => -1i8,
                    _ => return,
                };
                evt.prevent_default();
                let next = match props.kind {
                    TimeSegmentKind::Hour => t.add_hours(delta),
                    TimeSegmentKind::Minute => t.add_minutes(delta),
                    TimeSegmentKind::Second => t.add_seconds(delta),
                };
                ctx.set_value.call(next);
            },
            ..props.attributes,
            "{cur:02}"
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

/// AM/PM period toggle button for 12-hour time fields.
#[component]
pub fn Period(props: PeriodProps) -> Element {
    let ctx = use_context::<TimeFieldCtx>();
    let t = (ctx.value)();
    let label = if t.is_pm() { "PM" } else { "AM" };
    let is_disabled = (ctx.disabled)();
    rsx! {
        button {
            r#type: "button",
            aria_label: "AM or PM",
            disabled: is_disabled,
            "data-slot": "time-period",
            onclick: move |_| {
                if !is_disabled {
                    ctx.set_value.call(t.toggle_period());
                }
            },
            ..props.attributes,
            "{label}"
        }
    }
}
