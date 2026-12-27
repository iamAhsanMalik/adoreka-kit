//! Controls, selection, and form primitive fixtures for `#/harness`.

use std::collections::HashSet;

use adoreka_kit::styled::Input;
use adoreka_kit::ui::{
    CalendarDate, HsvColor, accordion, avatar, calendar, checkbox, collapsible, color_picker,
    combobox, radio_group, select, slider, switch, tabs, tag_group, toggle, toggle_group, toolbar,
};
use dioxus::prelude::*;

/// Mounts core controls, disclosures, tabs, and toolbar fixtures.
#[component]
pub fn ControlsHarness() -> Element {
    let default_pressed = HashSet::new();

    rsx! {
        section { "aria-label": "Controls Harness", style: "display: grid; gap: 1rem;",
            div { "data-testid": "harness-accordion",
                accordion::Root {
                    accordion::Item { index: 0,
                        accordion::Header { accordion::Trigger { "Item One" } }
                        accordion::Content { "Panel One" }
                    }
                    accordion::Item { index: 1,
                        accordion::Header { accordion::Trigger { "Item Two" } }
                        accordion::Content { "Panel Two" }
                    }
                }
            }
            div { "data-testid": "harness-avatar",
                avatar::Root { aria_label: "Alice Lee avatar",
                    avatar::Fallback { "AL" }
                }
            }
            div { "data-testid": "harness-checkbox",
                checkbox::Root { aria_label: "Accept terms".to_owned(),
                    checkbox::Indicator { "✓" }
                }
            }
            div { "data-testid": "harness-collapsible",
                collapsible::Root {
                    collapsible::Trigger { "Toggle section" }
                    collapsible::Content { "Collapsible body" }
                }
            }
            div { "data-testid": "harness-input",
                label { r#for: "harness-text-input", "Harness input" }
                Input { id: "harness-text-input", placeholder: "Type text..." }
            }
            div { "data-testid": "harness-radio-group",
                radio_group::Root {
                    value: None,
                    default_value: "a".to_owned(),
                    radio_group::Item { index: 0, value: "a".to_owned(), "Option A" }
                    radio_group::Item { index: 1, value: "b".to_owned(), "Option B" }
                }
            }
            div { "data-testid": "harness-slider",
                slider::Root {
                    default_value: 40.0,
                    slider::Track {
                        slider::Indicator {}
                        slider::Thumb { aria_label: "Volume".to_owned() }
                    }
                }
            }
            div { "data-testid": "harness-switch",
                switch::Root { aria_label: "Enable alerts".to_owned(),
                    switch::Thumb {}
                }
            }
            div { "data-testid": "harness-tabs",
                tabs::Root {
                    value: None,
                    default_value: "tab-1".to_owned(),
                    tabs::List {
                        tabs::Tab { value: "tab-1".to_owned(), index: 0, "Tab 1" }
                        tabs::Tab { value: "tab-2".to_owned(), index: 1, "Tab 2" }
                    }
                    tabs::Panel { value: "tab-1".to_owned(), index: 0, "First panel" }
                    tabs::Panel { value: "tab-2".to_owned(), index: 1, "Second panel" }
                }
            }
            div { "data-testid": "harness-toggle",
                toggle::Root { "Bold" }
            }
            div { "data-testid": "harness-toggle-group",
                toggle_group::Root {
                    pressed: None,
                    default_pressed,
                    toggle_group::Item { index: 0, "Left" }
                    toggle_group::Item { index: 1, "Right" }
                }
            }
            div { "data-testid": "harness-toolbar",
                toolbar::Root { aria_label: "Formatting".to_owned(),
                    toolbar::Button { index: 0, "Cut" }
                    toolbar::Separator {}
                    toolbar::Button { index: 1, "Paste" }
                }
            }
        }
    }
}

/// Mounts calendar, color picker, combobox, select, and tag group fixtures.
#[component]
pub fn SelectionFormsHarness() -> Element {
    rsx! {
        section { "aria-label": "Selection Harness", style: "display: grid; gap: 1rem;",
            div { "data-testid": "harness-calendar",
                calendar::Root {
                    default_value: Some(CalendarDate::new(2026, 3, 15)),
                    calendar::Header {
                        calendar::MonthTitle {}
                        calendar::Navigation {
                            calendar::PreviousMonthButton { "Previous month" }
                            calendar::NextMonthButton { "Next month" }
                        }
                    }
                    calendar::Grid {}
                }
            }
            div { "data-testid": "harness-color-picker",
                color_picker::Root {
                    default_value: HsvColor::new(210.0, 0.8, 0.9),
                    color_picker::Area { color_picker::Thumb {} }
                    color_picker::HueSlider {}
                    color_picker::Swatch {}
                }
            }
            div { "data-testid": "harness-combobox",
                combobox::Root::<String> {
                    combobox::Input { aria_label: "Framework".to_owned(), placeholder: "Search...".to_owned() }
                    combobox::Popup {
                        combobox::Item::<String> { index: 0, value: "dioxus".to_owned(), "Dioxus" }
                        combobox::Item::<String> { index: 1, value: "leptos".to_owned(), "Leptos" }
                    }
                }
            }
            div { "data-testid": "harness-select",
                select::Root::<String> {
                    default_value: Some("apple".to_owned()),
                    select::Trigger { aria_label: "Fruit".to_owned(),
                        select::Value { placeholder: "Pick fruit" }
                    }
                    select::Popup {
                        select::Item::<String> { index: 0, value: "apple".to_owned(), "Apple" }
                        select::Item::<String> { index: 1, value: "mango".to_owned(), "Mango" }
                    }
                }
            }
            div { "data-testid": "harness-tag-group",
                tag_group::Root::<String> {
                    default_value: Some("ui".to_owned()),
                    tag_group::Label { "Tags" }
                    tag_group::List {
                        tag_group::Item::<String> { index: 0, value: "ui".to_owned(), "UI" }
                        tag_group::Item::<String> { index: 1, value: "a11y".to_owned(), "A11y" }
                    }
                }
            }
        }
    }
}
