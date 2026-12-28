//! Validation, input resolution, and DOM sync helpers for OTP inputs.

use std::rc::Rc;

use dioxus::prelude::MountedData;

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

    pub(super) const fn input_mode(self) -> &'static str {
        match self {
            Self::Numeric => "numeric",
            Self::Alphanumeric | Self::Alphabetic => "text",
        }
    }
}

pub(super) enum OtpInputAction {
    Clear,
    Replace(char),
    Distribute(Vec<char>),
    Ignore,
}

pub(super) fn resolve_otp_input(
    raw: &str,
    cur_ch: Option<char>,
    pat: OtpPattern,
) -> OtpInputAction {
    if raw.is_empty() {
        return OtpInputAction::Clear;
    }
    let valid: Vec<char> = raw.chars().filter(|c| pat.matches_char(*c)).collect();
    if valid.is_empty() {
        return OtpInputAction::Ignore;
    }
    if let [first, second] = valid.as_slice()
        && let Some(existing) = cur_ch
        && (*first == existing || *second == existing)
    {
        let next = if *first == existing { *second } else { *first };
        return OtpInputAction::Replace(next);
    }
    OtpInputAction::Distribute(valid)
}

pub(super) fn apply_chars_from(
    current: &str,
    length: usize,
    start: usize,
    chars_in: &[char],
) -> String {
    let len = length.max(1);
    let mut chars: Vec<char> = current.chars().collect();
    while chars.len() < len {
        chars.push(' ');
    }
    chars.truncate(len);
    for (offset, &ch) in chars_in.iter().enumerate() {
        if let Some(target_idx) = start.checked_add(offset)
            && let Some(slot) = chars.get_mut(target_idx)
        {
            *slot = ch;
        }
    }
    chars.into_iter().filter(|c| !c.is_whitespace()).collect()
}

pub(super) fn slot_display_string(value: &str, index: usize) -> String {
    value.chars().nth(index).filter(|c| *c != ' ').map(|c| c.to_string()).unwrap_or_default()
}

/// Keeps the underlying browser `<input>` element value aligned when VDOM skips unchanged state.
pub(super) fn sync_input_dom_value(mounted: Option<Rc<MountedData>>, expected: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(data) = mounted
            && let Some(el) = data.downcast::<web_sys::HtmlInputElement>()
            && el.value() != expected
        {
            el.set_value(expected);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (mounted, expected);
    }
}

#[cfg(test)]
mod tests {
    use super::{OtpInputAction, OtpPattern, apply_chars_from, resolve_otp_input};

    #[test]
    fn resolve_otp_input_handles_clear_paste_invalid_and_overtype() {
        assert!(matches!(
            resolve_otp_input("", Some('1'), OtpPattern::Numeric),
            OtpInputAction::Clear
        ));
        assert!(matches!(
            resolve_otp_input("abc", Some('1'), OtpPattern::Numeric),
            OtpInputAction::Ignore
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
        match resolve_otp_input("11", Some('1'), OtpPattern::Numeric) {
            OtpInputAction::Replace(ch) => assert_eq!(ch, '1'),
            _ => panic!("expected replace on duplicate char"),
        }
    }

    #[test]
    fn apply_chars_from_guards_out_of_range_offsets() {
        assert_eq!(apply_chars_from("12", 4, 2, &['3', '4', '5']), "1234");
        assert_eq!(apply_chars_from("12", 4, 10, &['9']), "12");
        assert_eq!(apply_chars_from("123456", 4, 0, &[]), "1234");
        assert_eq!(apply_chars_from("", 0, 0, &['7']), "7");
        assert_eq!(apply_chars_from("1234", 4, 1, &[' ']), "134");
        assert_eq!(apply_chars_from("", 4, 2, &['5']), "5");
        assert_eq!(apply_chars_from("1 34", 4, 0, &['9']), "934");
    }
}
