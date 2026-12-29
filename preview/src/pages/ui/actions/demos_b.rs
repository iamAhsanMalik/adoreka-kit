//! Live variant demos for Actions & Form Controls (part 2: remaining 8 primitives).

use std::collections::HashSet;

use adoreka_kit::ui::{
    password_input, radio_group, rating, slider, split_button, switch, toggle, toggle_group,
};
use dioxus::prelude::*;

pub fn render_password_input(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.4rem; max-width: 24rem; width: 100%;",
            label { r#for: "doc-pass-demo", style: "font-size: 0.8rem; font-weight: 500;", "Account Password" }
            password_input::PasswordInput {
                id: "doc-pass-demo",
                show_strength: true,
                placeholder: "Type to evaluate strength…",
            }
            span { style: "font-size: 0.72rem; color: var(--kit-fg-secondary);",
                "Use 8+ characters with letters, numbers, and a symbol."
            }
        }
    }
}

pub fn render_radio_group(_s: bool) -> Element {
    rsx! { RadioGroupDemo {} }
}

#[component]
fn RadioGroupDemo() -> Element {
    let mut cadence = use_signal(|| "daily".to_owned());
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.15rem;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.375rem;", "Horizontal" }
                radio_group::Root { default_value: "a".to_owned(), horizontal: true, aria_label: "Horizontal options",
                    radio_group::Item { index: 0, value: "a", "Alpha" }
                    radio_group::Item { index: 1, value: "b", "Beta" }
                    radio_group::Item { index: 2, value: "c", "Gamma" }
                }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.375rem;",
                    "Vertical — Selected: {cadence.read()}"
                }
                radio_group::Root {
                    default_value: "daily".to_owned(),
                    horizontal: false,
                    aria_label: "Cadence",
                    on_value_change: move |v| cadence.set(v),
                    radio_group::Item { index: 0, value: "daily", "Daily" }
                    radio_group::Item { index: 1, value: "weekly", "Weekly" }
                    radio_group::Item { index: 2, value: "monthly", disabled: true, "Monthly (Disabled)" }
                }
            }
        }
    }
}

pub fn render_rating(_s: bool) -> Element {
    rsx! { RatingDemo {} }
}

#[component]
fn RatingDemo() -> Element {
    let mut score = use_signal(|| 3.0_f64);
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1.75rem; align-items: center;",
            div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);",
                    "Interactive ({score.read():.0} / 5)"
                }
                rating::Root {
                    default_value: 3.0,
                    max: 5,
                    aria_label: "Interactive rating",
                    on_value_change: move |v| score.set(v),
                    for i in 1..=5 { rating::Item { key: "{i}", value: i, "★" } }
                }
            }
            div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Disabled (4 / 5)" }
                rating::Root { default_value: 4.0, max: 5, disabled: true, aria_label: "Disabled rating",
                    for i in 1..=5 { rating::Item { key: "{i}", value: i, "★" } }
                }
            }
        }
    }
}

pub fn render_slider(_s: bool) -> Element {
    rsx! { SliderDemo {} }
}

#[component]
fn SliderDemo() -> Element {
    let mut volume = use_signal(|| 45.0_f64);
    let mut price = use_signal(|| (20.0_f64, 75.0_f64));
    let (low, high) = *price.read();
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.25rem; width: 100%;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.35rem;",
                    "Single Thumb — Volume: {volume.read():.0}%"
                }
                slider::Root {
                    default_value: 45.0,
                    min: 0.0,
                    max: 100.0,
                    on_value_change: move |v| volume.set(v),
                    slider::Track {
                        slider::Indicator {}
                        slider::Thumb { aria_label: "Volume" }
                    }
                }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.35rem;",
                    "Range (Dual) — ${low:.0} – ${high:.0}"
                }
                slider::Range {
                    default_value: (20.0, 75.0),
                    min: 0.0,
                    max: 100.0,
                    on_value_change: move |r| price.set(r),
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
        div { style: "display: flex; flex-wrap: wrap; gap: 1.25rem; align-items: center;",
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center; cursor: pointer;",
                switch::Root { aria_label: "Off switch", switch::Thumb {} }
                "Off"
            }
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center; cursor: pointer;",
                switch::Root { default_checked: true, aria_label: "On switch", switch::Thumb {} }
                "On"
            }
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center; opacity: 0.55;",
                switch::Root { disabled: true, default_checked: true, aria_label: "Disabled switch", switch::Thumb {} }
                "Disabled"
            }
        }
    }
}

pub fn render_toggle(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;",
            toggle::Root { "Bold" }
            toggle::Root { default_pressed: true, "Italic" }
            toggle::Root { disabled: true, "Disabled" }
            toggle::Root { aria_label: "Bookmark",
                svg {
                    width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                    stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                    "aria-hidden": "true",
                    path { d: "M19 21l-7-5-7 5V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z" }
                }
            }
        }
    }
}

pub fn render_toggle_group(_s: bool) -> Element {
    let single_default = HashSet::from([0_usize]);
    let multi_default = HashSet::from([0_usize, 2_usize]);
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1.5rem; align-items: flex-start;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.35rem;",
                    "Single-select (Alignment)"
                }
                toggle_group::Root { default_pressed: single_default, aria_label: "Alignment",
                    toggle_group::Item { index: 0, "Left" }
                    toggle_group::Item { index: 1, "Center" }
                    toggle_group::Item { index: 2, "Right" }
                }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.35rem;",
                    "Multi-select (Formatting)"
                }
                toggle_group::Root { allow_multiple_pressed: true, default_pressed: multi_default, aria_label: "Formatting",
                    toggle_group::Item { index: 0, "B" }
                    toggle_group::Item { index: 1, "I" }
                    toggle_group::Item { index: 2, "U" }
                }
            }
        }
    }
}
