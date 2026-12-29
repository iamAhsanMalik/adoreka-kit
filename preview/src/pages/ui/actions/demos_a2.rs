//! Live variant demos for Actions & Form Controls (part 1b: `FormField`, Label, `NumberField`, OTP).

use adoreka_kit::ui::{checkbox, form_field, label, number_field, otp_input};
use dioxus::prelude::*;

pub fn render_form_field(_s: bool) -> Element {
    rsx! { FormFieldDemo {} }
}

#[component]
fn FormFieldDemo() -> Element {
    let mut name = use_signal(|| "Adoreka Kit".to_owned());
    let len = name.read().chars().count();
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.875rem; max-width: 24rem; width: 100%;",
            form_field::FormField {
                for_id: "ff-name",
                label: "Project Name",
                required: true,
                hint: "Visible in workspace switcher.",
                character_count: Some((len, Some(40))),
                input {
                    id: "ff-name",
                    r#type: "text",
                    "data-slot": "input",
                    "data-size": "sm",
                    value: "{name.read()}",
                    oninput: move |evt| name.set(evt.value()),
                }
            }
            form_field::FormField {
                for_id: "ff-domain",
                label: "Custom Domain",
                error: "Domain is already claimed by another team.",
                input {
                    id: "ff-domain",
                    r#type: "text",
                    "data-slot": "input",
                    "data-size": "sm",
                    "data-invalid": "true",
                    value: "docs.example.com",
                }
            }
        }
    }
}

pub fn render_label(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; max-width: 22rem; width: 100%;",
            div { style: "display: flex; flex-direction: column; gap: 0.375rem;",
                label::Root { html_for: "lbl-demo-input", "Display Name *" }
                input {
                    id: "lbl-demo-input",
                    r#type: "text",
                    "data-slot": "input",
                    "data-size": "sm",
                    placeholder: "Click the label above to focus",
                }
            }
            div { style: "display: inline-flex; align-items: center; gap: 0.5rem;",
                checkbox::Root {
                    id: "lbl-demo-check",
                    default_checked: checkbox::CheckboxState::Checked,
                    aria_label: "Public profile",
                    checkbox::Indicator { "✓" }
                }
                label::Root { html_for: "lbl-demo-check", "Show profile publicly" }
            }
        }
    }
}

pub fn render_number_field(_s: bool) -> Element {
    rsx! { NumberFieldDemo {} }
}

#[component]
fn NumberFieldDemo() -> Element {
    let mut qty = use_signal(|| 12.0_f64);
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.4rem; align-items: flex-start;",
            span { style: "font-size: 0.78rem; font-weight: 500;", "Seat Quantity (0–100, step 2)" }
            number_field::Root {
                default_value: 12.0,
                min: 0.0,
                max: 100.0,
                step: 2.0,
                on_value_change: move |v| qty.set(v),
                number_field::Group {
                    number_field::Decrement { aria_label: "Decrease quantity", "−" }
                    number_field::Input { aria_label: "Seat quantity" }
                    number_field::Increment { aria_label: "Increase quantity", "+" }
                }
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Current value: {qty.read()}" }
        }
    }
}

pub fn render_otp_input(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;",
                    "Numeric (6 digits with separator)"
                }
                otp_input::Root { length: 6, pattern: otp_input::OtpPattern::Numeric,
                    otp_input::Group {
                        otp_input::Slot { index: 0 }
                        otp_input::Slot { index: 1 }
                        otp_input::Slot { index: 2 }
                    }
                    otp_input::Separator { "—" }
                    otp_input::Group {
                        otp_input::Slot { index: 3 }
                        otp_input::Slot { index: 4 }
                        otp_input::Slot { index: 5 }
                    }
                }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;",
                    "Alphanumeric (4 chars)"
                }
                otp_input::Root { length: 4, pattern: otp_input::OtpPattern::Alphanumeric,
                    otp_input::Group {
                        otp_input::Slot { index: 0 }
                        otp_input::Slot { index: 1 }
                        otp_input::Slot { index: 2 }
                        otp_input::Slot { index: 3 }
                    }
                }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;",
                    "Alphabetic (4 letters)"
                }
                otp_input::Root { length: 4, pattern: otp_input::OtpPattern::Alphabetic,
                    otp_input::Group {
                        otp_input::Slot { index: 0 }
                        otp_input::Slot { index: 1 }
                        otp_input::Slot { index: 2 }
                        otp_input::Slot { index: 3 }
                    }
                }
            }
        }
    }
}
