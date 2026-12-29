//! Static API specs for Actions & Form Controls (part 2: remaining 8 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const PASSWORD_INPUT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Password Input",
    description: "Secret text field with accessible visibility toggle and live 0–4 strength meter.",
    badge: Some("Meter"),
    styled_code: r#"use adoreka_kit::ui::password_input::PasswordInput;
use dioxus::prelude::*;

#[component]
pub fn AccountPasswordField() -> Element {
    rsx! {
        div { class: "flex flex-col gap-1.5 max-w-sm",
            label { r#for: "account-pass", "Account Password" }
            PasswordInput {
                id: "account-pass",
                show_strength: true,
                placeholder: "Type to evaluate strength…",
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::password_input::PasswordInput;
use dioxus::prelude::*;

#[component]
pub fn HeadlessPasswordInput() -> Element {
    rsx! { PasswordInput { id: "pass", show_strength: true, placeholder: "Enter password" } }
}"#,
    anatomy: "PasswordInput { id, show_strength, placeholder, on_input }",
    parts: &[PartRow {
        name: "PasswordInput",
        role: "group",
        desc: "Input row, toggle button, and role=\"meter\" bar.",
    }],
    props: &[PropRow {
        name: "show_strength",
        ty: "bool",
        default: "false",
        desc: "Renders strength meter.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "password-input | password-input-row | password-input-control | password-input-toggle | password-input-strength",
        target: "div/input/button",
        desc: "PasswordInput slots.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "password-input-toggle",
        behavior: "Toggles password/text type.",
    }],
    a11y_notes: "Strength meter exposes role=\"meter\" with aria-valuenow (0–4).",
};

pub const RADIO_GROUP_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Radio Group",
    description: "WAI-ARIA radiogroup supporting horizontal and vertical layouts with roving Arrow-key navigation.",
    badge: Some("H / V"),
    styled_code: r#"use adoreka_kit::ui::radio_group;
use dioxus::prelude::*;

#[component]
pub fn CadenceRadioGroup() -> Element {
    let mut cadence = use_signal(|| "daily".to_owned());
    rsx! {
        radio_group::Root {
            default_value: "daily".to_owned(),
            horizontal: false,
            aria_label: "Billing cadence",
            on_value_change: move |v| cadence.set(v),
            radio_group::Item { index: 0, value: "daily", "Daily" }
            radio_group::Item { index: 1, value: "weekly", "Weekly" }
            radio_group::Item { index: 2, value: "monthly", disabled: true, "Monthly (Disabled)" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::radio_group;
use dioxus::prelude::*;

#[component]
pub fn HeadlessRadioGroup() -> Element {
    rsx! {
        radio_group::Root { default_value: "a".to_owned(), horizontal: true, aria_label: "Options",
            radio_group::Item { index: 0, value: "a", "Alpha" }
            radio_group::Item { index: 1, value: "b", "Beta" }
        }
    }
}"#,
    anatomy: "radio_group::Root { horizontal, radio_group::Item { index, value } }",
    parts: &[
        PartRow {
            name: "radio_group::Root",
            role: "radiogroup",
            desc: "Manages selected value and navigation axis.",
        },
        PartRow {
            name: "radio_group::Item",
            role: "radio",
            desc: "Individual selectable radio item.",
        },
    ],
    props: &[
        PropRow {
            name: "horizontal",
            ty: "bool",
            default: "false",
            desc: "Horizontal layout/arrow axis when true, vertical when false.",
        },
        PropRow {
            name: "default_value",
            ty: "String",
            default: "\"\"",
            desc: "Initial selected item.",
        },
    ],
    variants_info: &[PropRow {
        name: "Item::index",
        ty: "usize",
        default: "required",
        desc: "Zero-based position used for roving tabindex.",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-state",
        values: "checked | unchecked",
        target: "button",
        desc: "Selection state.",
    }],
    keys: &[KeyRow {
        key: "Arrow keys",
        scope: "radio-group-item",
        behavior: "Moves focus and selection between radios.",
    }],
    a11y_notes: "Skips disabled items automatically during roving navigation.",
};

pub const RATING_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Rating",
    description: "Interactive or disabled star rating group with optional half-step keyboard stepping.",
    badge: Some("Stars"),
    styled_code: r#"use adoreka_kit::ui::rating;
use dioxus::prelude::*;

#[component]
pub fn StarRating() -> Element {
    let mut score = use_signal(|| 3.0_f64);
    rsx! {
        rating::Root {
            default_value: 3.0,
            max: 5,
            aria_label: "Product rating",
            on_value_change: move |v| score.set(v),
            for i in 1..=5 { rating::Item { key: "{i}", value: i, "★" } }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::rating;
use dioxus::prelude::*;

#[component]
pub fn HeadlessRating() -> Element {
    rsx! {
        rating::Root { default_value: 3.0, max: 5, aria_label: "Rating",
            for i in 1..=5 { rating::Item { key: "{i}", value: i, "{i}" } }
        }
    }
}"#,
    anatomy: "rating::Root { default_value, max, allow_half, disabled, rating::Item { value } }",
    parts: &[
        PartRow { name: "rating::Root", role: "radiogroup", desc: "Tracks current score." },
        PartRow { name: "rating::Item", role: "radio", desc: "Single star trigger." },
    ],
    props: &[
        PropRow { name: "default_value", ty: "f64", default: "0.0", desc: "Initial rating score." },
        PropRow { name: "max", ty: "usize", default: "5", desc: "Maximum score." },
        PropRow { name: "allow_half", ty: "bool", default: "false", desc: "0.5 keyboard steps." },
        PropRow { name: "disabled", ty: "bool", default: "false", desc: "Locks interaction." },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "rating | rating-item",
        target: "div/button",
        desc: "Rating slots.",
    }],
    keys: &[KeyRow {
        key: "ArrowLeft / ArrowRight",
        scope: "rating-item",
        behavior: "Adjusts selected star score.",
    }],
    a11y_notes: "Exposes filled state via data-filled and aria-checked.",
};

pub const SLIDER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Slider",
    description: "Single-value and dual-thumb range slider with track, range fill, indicator, and accessible thumbs.",
    badge: Some("Single/Range"),
    styled_code: r#"use adoreka_kit::ui::slider;
use dioxus::prelude::*;

#[component]
pub fn VolumeAndRangeSlider() -> Element {
    let mut volume = use_signal(|| 45.0_f64);
    rsx! {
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
}"#,
    headless_code: r#"use adoreka_kit::ui::slider;
use dioxus::prelude::*;

#[component]
pub fn HeadlessRangeSlider() -> Element {
    rsx! {
        slider::Range { default_value: (20.0, 75.0), min: 0.0, max: 100.0,
            slider::Track {
                slider::Indicator {}
                slider::Thumb { index: 0, aria_label: "Minimum" }
                slider::Thumb { index: 1, aria_label: "Maximum" }
            }
        }
    }
}"#,
    anatomy: "slider::Root { Track { Indicator {} Thumb {} } }  // or slider::Range { Track { Indicator {} Thumb { index: 0 } Thumb { index: 1 } } }",
    parts: &[
        PartRow {
            name: "slider::Root / Range",
            role: "div",
            desc: "Single-value or dual-thumb range container.",
        },
        PartRow {
            name: "slider::Track / Indicator",
            role: "div",
            desc: "Rail and filled progress segment.",
        },
        PartRow {
            name: "slider::Thumb",
            role: "slider",
            desc: "Focusable range thumb with aria-valuenow.",
        },
    ],
    props: &[
        PropRow {
            name: "Root::default_value / Range::default_value",
            ty: "f64 / (f64, f64)",
            default: "0.0 / (20.0, 80.0)",
            desc: "Single or dual-range initial value.",
        },
        PropRow {
            name: "min / max / step",
            ty: "f64",
            default: "0 / 100 / 1",
            desc: "Bounds and keyboard increment.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "slider | slider-track | slider-range | slider-indicator | slider-thumb",
        target: "div",
        desc: "Slider slots.",
    }],
    keys: &[KeyRow {
        key: "Arrow keys / Home / End",
        scope: "slider-thumb",
        behavior: "Steps value within bounds.",
    }],
    a11y_notes: "Exposes aria-valuemin, aria-valuemax, and aria-valuenow.",
};
