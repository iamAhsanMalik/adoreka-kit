//! Accessible one-time-password (OTP) segmented input primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{data_flag, dom, use_controlled, use_unique_id};

/// Allowed character set for OTP input slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OtpPattern {
    /// ASCII digits `0..=9` only.
    #[default]
    Numeric,
    /// ASCII digits and letters.
    Alphanumeric,
    /// ASCII letters only.
    Alphabetic,
}

impl OtpPattern {
    /// Returns `true` when `ch` satisfies this pattern.
    pub const fn matches_char(self, ch: char) -> bool {
        match self {
            Self::Numeric => ch.is_ascii_digit(),
            Self::Alphanumeric => ch.is_ascii_alphanumeric(),
            Self::Alphabetic => ch.is_ascii_alphabetic(),
        }
    }

    const fn input_mode(self) -> &'static str {
        match self {
            Self::Numeric => "numeric",
            Self::Alphanumeric | Self::Alphabetic => "text",
        }
    }
}

#[derive(Clone, Copy)]
struct OtpCtx {
    value: Memo<String>,
    set_value: Callback<String>,
    length: usize,
    pattern: OtpPattern,
    disabled: ReadSignal<bool>,
    base_id: Signal<String>,
}

impl OtpCtx {
    fn slot_char(&self, idx: usize) -> Option<char> {
        self.value.read().chars().nth(idx)
    }

    fn set_slot(&self, idx: usize, ch: Option<char>) {
        let mut chars: Vec<char> = self.value.read().chars().collect();
        while chars.len() < self.length {
            chars.push(' ');
        }
        if let Some(slot) = chars.get_mut(idx) {
            *slot = ch.unwrap_or(' ');
        }
        let next: String = chars.into_iter().collect::<String>().trim_end().to_string();
        self.set_value.call(next);
    }

    fn focus_slot(&self, idx: usize) {
        if idx < self.length {
            let base = self.base_id.read();
            dom::focus_element_by_id(&format!("{base}-slot-{idx}"));
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled OTP string value.
    pub value: ReadSignal<Option<String>>,
    /// Default OTP string when uncontrolled.
    #[props(default)]
    pub default_value: String,
    /// Total number of character slots.
    #[props(default = 6)]
    pub length: usize,
    /// Character validation pattern.
    #[props(default)]
    pub pattern: OtpPattern,
    /// Disables every slot.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when the OTP value updates.
    #[props(default)]
    pub on_value_change: Callback<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Group`], [`Slot`], and [`Separator`] elements.
    pub children: Element,
}

/// Top-level OTP input coordinator.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (value, set_value) =
        use_controlled(props.value, props.default_value, props.on_value_change);
    let base_id = use_unique_id();
    let length = props.length.max(1);

    use_context_provider(|| OtpCtx {
        value,
        set_value,
        length,
        pattern: props.pattern,
        disabled: props.disabled,
        base_id,
    });

    rsx! {
        div {
            "data-slot": "otp-input",
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Slot`] elements.
    pub children: Element,
}

/// Grouping wrapper (`role="group"`) for OTP character slots.
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! { div { role: "group", "data-slot": "otp-group", ..props.attributes, {props.children} } }
}

/// Props for [`Slot`].
#[derive(Props, Clone, PartialEq)]
pub struct SlotProps {
    /// Zero-based slot index.
    pub index: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Single-character OTP input slot with auto-advance and backspace retreat focus.
#[component]
pub fn Slot(props: SlotProps) -> Element {
    let ctx = use_context::<OtpCtx>();
    let base = ctx.base_id.read().clone();
    let id = format!("{base}-slot-{}", props.index);
    let ch = ctx.slot_char(props.index).filter(|c| *c != ' ');
    let display = ch.map(|c| c.to_string()).unwrap_or_default();
    let is_disabled = (ctx.disabled)();
    let label = format!("Digit {} of {}", props.index + 1, ctx.length);

    rsx! {
        input {
            id: "{id}",
            r#type: "text",
            inputmode: ctx.pattern.input_mode(),
            maxlength: "1",
            autocomplete: if props.index == 0 { "one-time-code" } else { "off" },
            aria_label: "{label}",
            disabled: is_disabled,
            value: "{display}",
            "data-slot": "otp-slot",
            "data-filled": data_flag(ch.is_some()),
            oninput: move |evt| {
                let raw = evt.value();
                if let Some(c) = raw.chars().last().filter(|c| ctx.pattern.matches_char(*c)) {
                    ctx.set_slot(props.index, Some(c));
                    ctx.focus_slot(props.index + 1);
                } else if raw.is_empty() {
                    ctx.set_slot(props.index, None);
                }
            },
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::Backspace) if display.is_empty() && props.index > 0 => {
                    ctx.focus_slot(props.index - 1);
                }
                Key::Named(NamedKey::ArrowLeft) if props.index > 0 => {
                    evt.prevent_default();
                    ctx.focus_slot(props.index - 1);
                }
                Key::Named(NamedKey::ArrowRight) => {
                    evt.prevent_default();
                    ctx.focus_slot(props.index + 1);
                }
                _ => {}
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Decorative separator glyph.
    #[props(default)]
    pub children: Element,
}

/// Decorative divider between OTP slot groups (`aria-hidden="true"`).
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    rsx! {
        span {
            role: "presentation",
            aria_hidden: "true",
            "data-slot": "otp-separator",
            ..props.attributes,
            {props.children}
        }
    }
}
