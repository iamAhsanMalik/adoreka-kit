//! Headless password-input primitive with visibility toggle and strength meter.

use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag};

/// Scores a candidate input string from `0` (empty) to `4` (strong) using pure character checks.
#[must_use]
pub fn evaluate_password_strength(candidate: &str) -> u8 {
    if candidate.is_empty() {
        return 0;
    }
    let mut score = u8::from(candidate.chars().count() >= 8);
    let has_upper = candidate.chars().any(char::is_uppercase);
    let has_lower = candidate.chars().any(char::is_lowercase);
    if has_upper && has_lower {
        score += 1;
    }
    if candidate.chars().any(|c| c.is_ascii_digit()) {
        score += 1;
    }
    if candidate.chars().any(|c| !c.is_alphanumeric()) {
        score += 1;
    }
    score.clamp(1, 4)
}

/// Password input control with accessible show/hide toggle and optional strength meter.
#[component]
pub fn PasswordInput(
    /// Optional explicit id for the `<input>` element.
    #[props(default)]
    id: Option<String>,
    /// Current input value when controlled.
    #[props(default)]
    value: Option<String>,
    /// Placeholder text rendered when empty.
    #[props(default = "Enter value...".to_owned())]
    placeholder: String,
    /// Disables the input and toggle button when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Marks the input as invalid via `aria-invalid`.
    #[props(default = false)]
    invalid: bool,
    /// Marks the input as required via `aria-required`.
    #[props(default = false)]
    required: bool,
    /// Renders a `role="meter"` strength indicator when `true`.
    #[props(default = false)]
    show_strength: bool,
    /// Called with the updated value whenever the user types.
    #[props(default)]
    on_input: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the outer container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut visible = use_signal(|| false);
    let mut local_val = use_signal(String::new);
    let is_controlled = value.is_some();
    let mut controlled_sig = use_signal(|| is_controlled);
    use_effect(use_reactive!(|(is_controlled,)| {
        if *controlled_sig.peek() != is_controlled {
            controlled_sig.set(is_controlled);
        }
    }));
    let current = value.unwrap_or_else(|| local_val.read().clone());
    let score = evaluate_password_strength(&current);
    let strength_label = match score {
        0 => "Empty",
        1 => "Weak",
        2 => "Fair",
        3 => "Good",
        _ => "Strong",
    };

    rsx! {
        div {
            "data-slot": "password-input",
            "data-visible": data_flag(visible()),
            "data-invalid": data_flag(invalid),
            "data-disabled": data_flag(disabled),
            ..attributes,
            div {
                "data-slot": "password-input-row",
                input {
                    id,
                    r#type: if visible() { "text" } else { "password" },
                    value: current,
                    placeholder,
                    disabled,
                    required,
                    aria_invalid: aria_bool(invalid),
                    aria_required: aria_bool(required),
                    "data-slot": "password-input-control",
                    oninput: move |evt| {
                        let next = evt.value();
                        if !*controlled_sig.peek() {
                            local_val.set(next.clone());
                        }
                        if let Some(handler) = on_input {
                            handler.call(next);
                        }
                    },
                }
                button {
                    r#type: "button",
                    disabled,
                    "data-slot": "password-input-toggle",
                    aria_pressed: aria_bool(visible()),
                    "aria-label": "Show password",
                    onclick: move |_| {
                        if !disabled {
                            visible.set(!visible());
                        }
                    },
                    "Show"
                }
            }
            if show_strength {
                div {
                    role: "meter",
                    "aria-label": "Input strength",
                    aria_valuemin: "0",
                    aria_valuemax: "4",
                    aria_valuenow: "{score}",
                    aria_valuetext: strength_label,
                    "data-slot": "password-input-strength",
                    "data-score": "{score}",
                    {strength_label}
                }
            }
        }
    }
}
