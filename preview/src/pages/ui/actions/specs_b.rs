//! Static API specs for Actions & Form Controls (part 2: remaining 8 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const PASSWORD_INPUT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Password Input",
    description: "Secret text field with accessible visibility toggle and live 0–4 strength meter.",
    badge: Some("Meter"),
    styled_code: "use adoreka_kit::ui::password_input::PasswordInput;\nrsx! { PasswordInput { show_strength: true } }",
    headless_code: "// Omit AdorekaStyles for unstyled markup.",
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
    styled_code: "use adoreka_kit::ui::radio_group;\nrsx! { radio_group::Root { horizontal: true, radio_group::Item { index: 0, value: \"a\", \"Alpha\" } } }",
    headless_code: "// Works with zero CSS.",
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
    styled_code: "use adoreka_kit::ui::rating;\nrsx! { rating::Root { default_value: 3.0, max: 5, /* rating::Item */ } }",
    headless_code: "// Zero CSS required.",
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
    styled_code: "use adoreka_kit::ui::slider;\nrsx! { slider::Root { default_value: 45.0, slider::Track { slider::Indicator {} slider::Thumb { aria_label: \"Volume\" } } } }",
    headless_code: "// Dual-thumb: use slider::Range { default_value: (20.0, 75.0), slider::Track { slider::Indicator {} slider::Thumb { index: 0 } slider::Thumb { index: 1 } } }.",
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

pub const SPLIT_BUTTON_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Split Button",
    description: "Primary action button joined with a secondary popup menu trigger for related actions.",
    badge: Some("Menu"),
    styled_code: "use adoreka_kit::ui::split_button::*;\nrsx! { SplitButton { label: \"Deploy\", items, on_click, on_select } }",
    headless_code: "// Same API without AdorekaStyles.",
    anatomy: "SplitButton { label, items, align, on_click, on_select }",
    parts: &[PartRow {
        name: "SplitButton",
        role: "group",
        desc: "Primary button, menu trigger, and popup menu.",
    }],
    props: &[
        PropRow { name: "label", ty: "String", default: "required", desc: "Primary action label." },
        PropRow {
            name: "items",
            ty: "Vec<SplitButtonItem>",
            default: "[]",
            desc: "Secondary menu items.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "split-button | split-button-primary | split-button-trigger | split-button-menu | split-button-item",
        target: "div/button",
        desc: "Split button slots.",
    }],
    keys: &[KeyRow {
        key: "Escape",
        scope: "split-button-menu",
        behavior: "Dismisses secondary action menu.",
    }],
    a11y_notes: "Trigger maintains min-width/min-height >= 2rem (WCAG 2.5.8).",
};

pub const SWITCH_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Switch",
    description: "Binary on/off toggle switch with animated thumb and WAI-ARIA switch role.",
    badge: Some("ARIA"),
    styled_code: "use adoreka_kit::ui::switch;\nrsx! { switch::Root { default_checked: true, aria_label: \"Alerts\", switch::Thumb {} } }",
    headless_code: "// Pure role=\"switch\" button with zero CSS.",
    anatomy: "switch::Root { switch::Thumb {} }",
    parts: &[
        PartRow { name: "switch::Root", role: "switch", desc: "Interactive switch track." },
        PartRow { name: "switch::Thumb", role: "span", desc: "Sliding visual indicator." },
    ],
    props: &[
        PropRow {
            name: "default_checked",
            ty: "bool",
            default: "false",
            desc: "Initial checked state.",
        },
        PropRow { name: "disabled", ty: "bool", default: "false", desc: "Disables toggling." },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state",
        values: "checked | unchecked",
        target: "button",
        desc: "Active switch state.",
    }],
    keys: &[KeyRow { key: "Space / Enter", scope: "switch", behavior: "Toggles on/off state." }],
    a11y_notes: "Emits role=\"switch\" and aria-checked.",
};

pub const TOGGLE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Toggle",
    description: "Standalone two-state pressed button for formatting or filter toggles.",
    badge: Some("Pressed"),
    styled_code: "use adoreka_kit::ui::toggle;\nrsx! { toggle::Root { default_pressed: true, \"Italic\" } }",
    headless_code: "// Native button with aria-pressed.",
    anatomy: "toggle::Root { children }",
    parts: &[PartRow {
        name: "toggle::Root",
        role: "button",
        desc: "Tracks pressed boolean state.",
    }],
    props: &[PropRow {
        name: "default_pressed",
        ty: "bool",
        default: "false",
        desc: "Initial pressed state.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state",
        values: "on | off",
        target: "button",
        desc: "Pressed state.",
    }],
    keys: &[KeyRow { key: "Space / Enter", scope: "toggle", behavior: "Toggles pressed state." }],
    a11y_notes: "Synchronizes aria-pressed=\"true|false\".",
};

pub const TOGGLE_GROUP_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Toggle Group",
    description: "Single- or multi-select toggle group with roving keyboard focus.",
    badge: Some("S / M"),
    styled_code: "use std::collections::HashSet;\nuse adoreka_kit::ui::toggle_group;\nrsx! { toggle_group::Root { allow_multiple_pressed: true, default_pressed: HashSet::from([0]), toggle_group::Item { index: 0, \"B\" } } }",
    headless_code: "// Zero CSS required.",
    anatomy: "toggle_group::Root { default_pressed, allow_multiple_pressed, toggle_group::Item { index } }",
    parts: &[
        PartRow { name: "toggle_group::Root", role: "group", desc: "Tracks pressed index set." },
        PartRow {
            name: "toggle_group::Item",
            role: "button",
            desc: "Toggle item with aria-pressed.",
        },
    ],
    props: &[
        PropRow {
            name: "default_pressed",
            ty: "HashSet<usize>",
            default: "empty",
            desc: "Initial pressed item indices.",
        },
        PropRow {
            name: "allow_multiple_pressed",
            ty: "bool",
            default: "false",
            desc: "Enables multi-selection.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "toggle-group | toggle-group-item",
        target: "div/button",
        desc: "Toggle group slots.",
    }],
    keys: &[KeyRow {
        key: "Arrow keys",
        scope: "toggle-group-item",
        behavior: "Roving focus across items.",
    }],
    a11y_notes: "Maintains keyboard group navigation and aria-pressed.",
};
