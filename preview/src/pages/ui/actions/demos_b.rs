//! Live variant demos for Actions & Form Controls (part 2: remaining 8 primitives).

use std::collections::HashSet;

use adoreka_kit::ui::{
    password_input, radio_group, rating, slider, split_button, switch, toggle, toggle_group,
};
use dioxus::prelude::*;

pub fn render_password_input(_s: bool) -> Element {
    rsx! {
        div { style: "max-width: 24rem;",
            password_input::PasswordInput {
                id: "doc-pass-demo",
                show_strength: true,
                placeholder: "Type to evaluate strength…",
            }
        }
    }
}

pub fn render_radio_group(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.375rem;", "Horizontal" }
                radio_group::Root { default_value: "a".to_owned(), horizontal: true, aria_label: "Horizontal options",
                    radio_group::Item { index: 0, value: "a", "Alpha" }
                    radio_group::Item { index: 1, value: "b", "Beta" }
                    radio_group::Item { index: 2, value: "c", "Gamma" }
                }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.375rem;", "Vertical" }
                radio_group::Root { default_value: "daily".to_owned(), horizontal: false, aria_label: "Cadence",
                    radio_group::Item { index: 0, value: "daily", "Daily" }
                    radio_group::Item { index: 1, value: "weekly", "Weekly" }
                    radio_group::Item { index: 2, value: "monthly", disabled: true, "Monthly (Disabled)" }
                }
            }
        }
    }
}

pub fn render_rating(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1.5rem; align-items: center;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary);", "Interactive" }
                rating::Root { default_value: 3.0, max: 5, aria_label: "Interactive rating",
                    for i in 1..=5 { rating::Item { key: "{i}", value: i, "★" } }
                }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary);", "Disabled" }
                rating::Root { default_value: 4.0, max: 5, disabled: true, aria_label: "Disabled rating",
                    for i in 1..=5 { rating::Item { key: "{i}", value: i, "★" } }
                }
            }
        }
    }
}

pub fn render_slider(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.25rem;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;", "Single Thumb" }
                slider::Root { default_value: 45.0, min: 0.0, max: 100.0,
                    slider::Track {
                        slider::Indicator {}
                        slider::Thumb { aria_label: "Volume" }
                    }
                }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;", "Range (Dual)" }
                slider::Range { default_value: (20.0, 75.0), min: 0.0, max: 100.0,
                    slider::Track {
                        slider::Indicator {}
                        slider::Thumb { index: 0, aria_label: "Minimum price" }
                        slider::Thumb { index: 1, aria_label: "Maximum price" }
                    }
                }
            }
        }
    }
}

pub fn render_split_button(_s: bool) -> Element {
    rsx! { SplitButtonDemo {} }
}

#[component]
fn SplitButtonDemo() -> Element {
    let mut last = use_signal(|| "Ready".to_owned());
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center;",
            split_button::SplitButton {
                label: "Deploy",
                items: vec![
                    split_button::SplitButtonItem::new("staging", "Deploy to Staging"),
                    split_button::SplitButtonItem::new("canary", "Canary 10%"),
                    split_button::SplitButtonItem::new("rollback", "Rollback").disabled(true),
                ],
                on_click: move |()| last.set("Deployed production".to_owned()),
                on_select: move |id| last.set(format!("Selected: {id}")),
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "{last.read()}" }
        }
    }
}

pub fn render_switch(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1rem; align-items: center;",
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center;",
                switch::Root { aria_label: "Off switch", switch::Thumb {} }
                "Off"
            }
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center;",
                switch::Root { default_checked: true, aria_label: "On switch", switch::Thumb {} }
                "On"
            }
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center;",
                switch::Root { disabled: true, default_checked: true, aria_label: "Disabled switch", switch::Thumb {} }
                "Disabled"
            }
        }
    }
}

pub fn render_toggle(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem;",
            toggle::Root { "Bold" }
            toggle::Root { default_pressed: true, "Italic" }
            toggle::Root { disabled: true, "Disabled" }
        }
    }
}

pub fn render_toggle_group(_s: bool) -> Element {
    let single_default = HashSet::from([0_usize]);
    let multi_default = HashSet::from([0_usize, 2_usize]);
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1rem;",
            toggle_group::Root { default_pressed: single_default, aria_label: "Alignment",
                toggle_group::Item { index: 0, "Left" }
                toggle_group::Item { index: 1, "Center" }
                toggle_group::Item { index: 2, "Right" }
            }
            toggle_group::Root { allow_multiple_pressed: true, default_pressed: multi_default, aria_label: "Formatting",
                toggle_group::Item { index: 0, "B" }
                toggle_group::Item { index: 1, "I" }
                toggle_group::Item { index: 2, "U" }
            }
        }
    }
}
