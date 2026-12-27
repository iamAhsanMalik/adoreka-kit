//! Accessible one-time-password (OTP) segmented input primitives.

use std::rc::Rc;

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
    length: Signal<usize>,
    pattern: Signal<OtpPattern>,
    disabled: ReadSignal<bool>,
    base_id: Signal<String>,
    mounted: Signal<Vec<Option<Rc<MountedData>>>>,
}

impl OtpCtx {
    fn slot_char(&self, idx: usize) -> Option<char> {
        self.value.read().chars().nth(idx)
    }

    fn set_chars_from(&self, start: usize, chars_in: &[char]) {
        let len = *self.length.peek();
        let mut chars: Vec<char> = self.value.read().chars().collect();
        while chars.len() < len {
            chars.push(' ');
        }
        chars.truncate(len);
        for (offset, &ch) in chars_in.iter().enumerate() {
            if let Some(slot) = chars.get_mut(start + offset) {
                *slot = ch;
            }
        }
        let next: String = chars.into_iter().collect::<String>().trim_end().to_string();
        self.set_value.call(next);
    }

    fn register_mounted(&mut self, idx: usize, data: Rc<MountedData>) {
        let mut slots = self.mounted.write();
        if slots.len() <= idx {
            slots.resize_with(idx + 1, || None);
        }
        slots[idx] = Some(data);
    }

    fn focus_slot(&self, idx: usize) {
        let len = *self.length.peek();
        if idx < len {
            let mounted = self.mounted.peek().get(idx).cloned().flatten();
            let base = self.base_id.peek().clone();
            dom::focus_mounted(mounted, &format!("{base}-slot-{idx}"));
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
    let len_prop = props.length.max(1);
    let pat_prop = props.pattern;
    let mut length = use_signal(|| len_prop);
    let mut pattern = use_signal(|| pat_prop);
    let mounted = use_signal(Vec::new);
    use_effect(use_reactive!(|(len_prop, pat_prop)| {
        if *length.peek() != len_prop {
            length.set(len_prop);
        }
        if *pattern.peek() != pat_prop {
            pattern.set(pat_prop);
        }
    }));

    use_context_provider(|| OtpCtx {
        value,
        set_value,
        length,
        pattern,
        disabled: props.disabled,
        base_id,
        mounted,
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

enum OtpInputAction {
    Clear,
    Replace(char),
    Distribute(Vec<char>),
    Ignore,
}

fn resolve_otp_input(raw: &str, cur_ch: Option<char>, pat: OtpPattern) -> OtpInputAction {
    if raw.is_empty() {
        return OtpInputAction::Clear;
    }
    let valid: Vec<char> = raw.chars().filter(|c| pat.matches_char(*c)).collect();
    if valid.is_empty() {
        return OtpInputAction::Ignore;
    }
    if valid.len() == 2
        && let Some(existing) = cur_ch
        && (valid[0] == existing || valid[1] == existing)
    {
        let next = if valid[0] == existing { valid[1] } else { valid[0] };
        return OtpInputAction::Replace(next);
    }
    OtpInputAction::Distribute(valid)
}

/// Single-character OTP input slot with auto-advance, paste distribution, and backspace retreat.
#[component]
pub fn Slot(props: SlotProps) -> Element {
    let mut ctx = use_context::<OtpCtx>();
    let base = ctx.base_id.read().clone();
    let id = format!("{base}-slot-{}", props.index);
    let ch = ctx.slot_char(props.index).filter(|c| *c != ' ');
    let display = ch.map(|c| c.to_string()).unwrap_or_default();
    let is_disabled = (ctx.disabled)();
    let len = *ctx.length.read();
    let pat = *ctx.pattern.read();
    let label = format!("Digit {} of {len}", props.index + 1);

    rsx! {
        input {
            id: "{id}",
            r#type: "text",
            inputmode: pat.input_mode(),
            autocomplete: if props.index == 0 { "one-time-code" } else { "off" },
            aria_label: "{label}",
            disabled: is_disabled,
            value: "{display}",
            "data-slot": "otp-slot",
            "data-filled": data_flag(ch.is_some()),
            "data-disabled": data_flag(is_disabled),
            onmounted: move |evt| ctx.register_mounted(props.index, evt.data()),
            oninput: move |evt| {
                if (ctx.disabled)() {
                    return;
                }
                let raw = evt.value();
                let cur_ch = ctx.slot_char(props.index).filter(|c| *c != ' ');
                let cur_pat = *ctx.pattern.peek();
                let max_idx = (*ctx.length.peek()).saturating_sub(1);
                match resolve_otp_input(&raw, cur_ch, cur_pat) {
                    OtpInputAction::Clear => ctx.set_chars_from(props.index, &[' ']),
                    OtpInputAction::Replace(next) => {
                        ctx.set_chars_from(props.index, &[next]);
                        ctx.focus_slot((props.index + 1).min(max_idx));
                    }
                    OtpInputAction::Distribute(valid) => {
                        let count = valid.len();
                        ctx.set_chars_from(props.index, &valid);
                        ctx.focus_slot((props.index + count).min(max_idx));
                    }
                    OtpInputAction::Ignore => {}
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
                Key::Named(NamedKey::Home) => {
                    evt.prevent_default();
                    ctx.focus_slot(0);
                }
                Key::Named(NamedKey::End) => {
                    evt.prevent_default();
                    ctx.focus_slot((*ctx.length.peek()).saturating_sub(1));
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

#[cfg(test)]
mod tests {
    use super::{OtpInputAction, OtpPattern, resolve_otp_input};

    #[test]
    fn resolve_otp_input_handles_clear_paste_and_overtype() {
        assert!(matches!(
            resolve_otp_input("", Some('1'), OtpPattern::Numeric),
            OtpInputAction::Clear
        ));
        match resolve_otp_input("123456", None, OtpPattern::Numeric) {
            OtpInputAction::Distribute(chars) => {
                assert_eq!(chars, vec!['1', '2', '3', '4', '5', '6']);
            }
            _ => panic!("expected paste distribution"),
        }
        match resolve_otp_input("19", Some('1'), OtpPattern::Numeric) {
            OtpInputAction::Replace(ch) => assert_eq!(ch, '9'),
            _ => panic!("expected replace on overtype"),
        }
        match resolve_otp_input("91", Some('1'), OtpPattern::Numeric) {
            OtpInputAction::Replace(ch) => assert_eq!(ch, '9'),
            _ => panic!("expected replace when new char prepended"),
        }
    }
}
