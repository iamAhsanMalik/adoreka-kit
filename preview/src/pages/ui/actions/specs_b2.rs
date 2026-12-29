//! Static API specs for Actions & Form Controls (part 2b: `SplitButton`, Switch, Toggle, `ToggleGroup`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const SPLIT_BUTTON_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Split Button",
    description: "Primary action button joined with a secondary popup menu trigger for related actions.",
    badge: Some("Menu"),
    styled_code: r#"use adoreka_kit::ui::split_button::{SplitButton, SplitButtonItem};
use dioxus::prelude::*;

#[component]
pub fn DeploySplitButton() -> Element {
    let mut last = use_signal(|| "Ready".to_owned());
    let items = vec![
        SplitButtonItem::new("staging", "Deploy to Staging"),
        SplitButtonItem::new("canary", "Canary 10%"),
        SplitButtonItem::new("rollback", "Rollback").disabled(true),
    ];
    rsx! {
        SplitButton {
            label: "Deploy",
            items,
            on_click: move |()| last.set("Deployed production".to_owned()),
            on_select: move |id| last.set(format!("Selected: {id}")),
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::split_button::{SplitButton, SplitButtonItem};
use dioxus::prelude::*;

#[component]
pub fn HeadlessSplitButton() -> Element {
    let items = vec![SplitButtonItem::new("staging", "Deploy to Staging")];
    rsx! {
        SplitButton { label: "Deploy", items, on_click: move |()| {}, on_select: move |_| {} }
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::switch;
use dioxus::prelude::*;

#[component]
pub fn AlertsSwitch() -> Element {
    let mut enabled = use_signal(|| true);
    rsx! {
        label { class: "inline-flex items-center gap-2 cursor-pointer",
            switch::Root {
                default_checked: true,
                aria_label: "Enable alerts",
                on_checked_change: move |v| enabled.set(v),
                switch::Thumb {}
            }
            if *enabled.read() { "Alerts On" } else { "Alerts Off" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::switch;
use dioxus::prelude::*;

#[component]
pub fn HeadlessSwitch() -> Element {
    rsx! {
        switch::Root { default_checked: true, aria_label: "Alerts", switch::Thumb {} }
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::toggle;
use dioxus::prelude::*;

#[component]
pub fn FormattingToggles() -> Element {
    let mut italic = use_signal(|| true);
    rsx! {
        toggle::Root {
            default_pressed: true,
            on_pressed_change: move |v| italic.set(v),
            "Italic"
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::toggle;
use dioxus::prelude::*;

#[component]
pub fn HeadlessToggle() -> Element {
    rsx! { toggle::Root { default_pressed: true, "Italic" } }
}"#,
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
    styled_code: r#"use std::collections::HashSet;
use adoreka_kit::ui::toggle_group;
use dioxus::prelude::*;

#[component]
pub fn FormattingToggleGroup() -> Element {
    rsx! {
        toggle_group::Root {
            allow_multiple_pressed: true,
            default_pressed: HashSet::from([0_usize, 2_usize]),
            aria_label: "Text formatting",
            toggle_group::Item { index: 0, "B" }
            toggle_group::Item { index: 1, "I" }
            toggle_group::Item { index: 2, "U" }
        }
    }
}"#,
    headless_code: r#"use std::collections::HashSet;
use adoreka_kit::ui::toggle_group;
use dioxus::prelude::*;

#[component]
pub fn HeadlessToggleGroup() -> Element {
    rsx! {
        toggle_group::Root { default_pressed: HashSet::from([0_usize]), aria_label: "Alignment",
            toggle_group::Item { index: 0, "Left" }
            toggle_group::Item { index: 1, "Center" }
            toggle_group::Item { index: 2, "Right" }
        }
    }
}"#,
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
