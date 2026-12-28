//! Accessible one-time-password (OTP) segmented input primitives.

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{data_flag, dom, use_controlled, use_unique_id};

mod helpers;

pub use helpers::OtpPattern;
use helpers::{
    OtpInputAction, apply_chars_from, resolve_otp_input, slot_display_string, sync_input_dom_value,
};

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
        if idx >= *self.length.read() {
            return None;
        }
        self.value.read().chars().nth(idx)
    }

    fn slot_mounted(&self, idx: usize) -> Option<Rc<MountedData>> {
        self.mounted.peek().get(idx).cloned().flatten()
    }

    fn set_chars_from(&self, start: usize, chars_in: &[char]) {
        let len = *self.length.peek();
        let next = apply_chars_from(&self.value.read(), len, start, chars_in);
        self.set_value.call(next);
    }

    fn sync_slot_dom(&self, idx: usize) {
        let actual = self.value.read().clone();
        sync_input_dom_value(self.slot_mounted(idx), &slot_display_string(&actual, idx));
    }

    fn register_mounted(&mut self, idx: usize, data: Rc<MountedData>) {
        let mut slots = self.mounted.write();
        if slots.len() <= idx {
            slots.resize_with(idx + 1, || None);
        }
        if let Some(slot) = slots.get_mut(idx) {
            *slot = Some(data);
        }
    }

    fn focus_slot(&self, idx: usize) {
        let len = *self.length.peek();
        if idx < len {
            let mounted = self.slot_mounted(idx);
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

fn handle_slot_input(ctx: OtpCtx, index: usize, raw: &str) {
    let len = *ctx.length.peek();
    if (ctx.disabled)() || index >= len {
        return;
    }
    let cur_ch = ctx.slot_char(index).filter(|c| *c != ' ');
    let cur_pat = *ctx.pattern.peek();
    let max_idx = len.saturating_sub(1);
    match resolve_otp_input(raw, cur_ch, cur_pat) {
        OtpInputAction::Clear => {
            ctx.set_chars_from(index, &[' ']);
            ctx.sync_slot_dom(index);
        }
        OtpInputAction::Replace(ch) => {
            ctx.set_chars_from(index, &[ch]);
            ctx.sync_slot_dom(index);
            ctx.focus_slot(index.saturating_add(1).min(max_idx));
        }
        OtpInputAction::Distribute(valid) => {
            let count = valid.len();
            ctx.set_chars_from(index, &valid);
            ctx.sync_slot_dom(index);
            ctx.focus_slot(index.saturating_add(count).min(max_idx));
        }
        OtpInputAction::Ignore => {
            let expected = cur_ch.map(|c| c.to_string()).unwrap_or_default();
            sync_input_dom_value(ctx.slot_mounted(index), &expected);
        }
    }
}

fn handle_slot_paste(ctx: OtpCtx, index: usize, evt: &ClipboardEvent) {
    let len = *ctx.length.peek();
    if (ctx.disabled)() || index >= len {
        return;
    }
    let Some(text) = evt.data_transfer().get_as_text() else {
        return;
    };
    if text.is_empty() {
        return;
    }
    evt.prevent_default();
    let cur_pat = *ctx.pattern.peek();
    let valid: Vec<char> = text.chars().filter(|c| cur_pat.matches_char(*c)).collect();
    if valid.is_empty() {
        let cur = ctx.slot_char(index).filter(|c| *c != ' ');
        let expected = cur.map(|c| c.to_string()).unwrap_or_default();
        sync_input_dom_value(ctx.slot_mounted(index), &expected);
        return;
    }
    let max_idx = (*ctx.length.peek()).saturating_sub(1);
    let count = valid.len();
    ctx.set_chars_from(index, &valid);
    ctx.sync_slot_dom(index);
    ctx.focus_slot(index.saturating_add(count).min(max_idx));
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
    let label = format!("Digit {} of {len}", props.index.saturating_add(1));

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
            oninput: move |evt| handle_slot_input(ctx, props.index, &evt.value()),
            onpaste: move |evt| handle_slot_paste(ctx, props.index, &evt),
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::Backspace)
                    if ctx.slot_char(props.index).is_none_or(|c| c == ' ')
                        && props.index > 0 =>
                {
                    evt.prevent_default();
                    let prev = props.index - 1;
                    if !(ctx.disabled)() {
                        ctx.set_chars_from(prev, &[' ']);
                        ctx.sync_slot_dom(prev);
                    }
                    ctx.focus_slot(prev);
                }
                Key::Named(NamedKey::ArrowLeft) if props.index > 0 => {
                    evt.prevent_default();
                    ctx.focus_slot(props.index - 1);
                }
                Key::Named(NamedKey::ArrowRight) => {
                    evt.prevent_default();
                    ctx.focus_slot(props.index.saturating_add(1));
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
