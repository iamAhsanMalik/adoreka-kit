//! Accessible segmented time input primitives (`TimeValue`, `role="spinbutton"`).

mod value;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{RovingState, data_flag, use_controlled, use_roving_state};

pub use value::{TimeSegmentKind, TimeValue};
use value::{apply_segment_digit, set_segment_bound};

const PERIOD_SLOT: usize = 3;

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
    let (t, slot, h12) = ((ctx.value)(), kind.slot_index(), *ctx.hour_12_mode.peek());
    let mods = evt.modifiers();
    let shortcut = mods.ctrl() || mods.meta() || mods.alt();
    match evt.key() {
        Key::Named(k @ (NamedKey::ArrowUp | NamedKey::ArrowDown)) => {
            evt.prevent_default();
            buf.set(None);
            let d = if k == NamedKey::ArrowUp { 1 } else { -1 };
            ctx.set_value.call(match kind {
                TimeSegmentKind::Hour => t.add_hours(d),
                TimeSegmentKind::Minute => t.add_minutes(d),
                TimeSegmentKind::Second => t.add_seconds(d),
            });
        }
        Key::Named(k @ (NamedKey::ArrowLeft | NamedKey::ArrowRight)) => {
            evt.prevent_default();
            buf.set(None);
            ctx.roving.focus_move(slot, if k == NamedKey::ArrowRight { 1 } else { -1 }, false);
        }
        Key::Named(k @ (NamedKey::Home | NamedKey::End | NamedKey::Backspace)) => {
            evt.prevent_default();
            buf.set(None);
            let next = match k {
                NamedKey::End => set_segment_bound(t, kind, h12, true),
                NamedKey::Backspace if kind == TimeSegmentKind::Hour && h12 => {
                    TimeValue::new(if t.is_pm() { 12 } else { 0 }, t.minute, t.second)
                }
                _ => set_segment_bound(t, kind, h12, false),
            };
            ctx.set_value.call(next);
        }
        Key::Character(ref ch) if !shortcut && ch.len() == 1 => {
            if let Some(d) = ch.chars().next().and_then(|c| c.to_digit(10)) {
                evt.prevent_default();
                // to_digit(10) always yields 0..=9.
                #[allow(clippy::cast_possible_truncation)]
                let (next, nbuf) = apply_segment_digit(t, kind, h12, *buf.peek(), d as u8);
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
    let mods = evt.modifiers();
    let shortcut = mods.ctrl() || mods.meta() || mods.alt();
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
        Key::Character(ref c) if !shortcut && c.eq_ignore_ascii_case("a") => {
            Some(if cur.is_pm() { cur.toggle_period() } else { cur })
        }
        Key::Character(ref c) if !shortcut && c.eq_ignore_ascii_case("p") => {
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
    let label = if t.is_pm() { "PM" } else { "AM" };
    ctx.roving.register(PERIOD_SLOT, pid.clone(), is_disabled);
    rsx! {
        button {
            id: "{pid}", r#type: "button", aria_label: "{label}, period", disabled: is_disabled,
            "data-slot": "time-period",
            onmounted: move |evt| ctx.roving.register_mounted(PERIOD_SLOT, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(PERIOD_SLOT),
            onclick: move |_| if !(ctx.disabled)() { ctx.set_value.call((ctx.value)().toggle_period()); },
            onkeydown: move |evt| handle_period_key(&ctx, &evt),
            ..props.attributes, "{label}"
        }
    }
}
