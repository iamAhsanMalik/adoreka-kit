//! Regression tests for PR 5 Wave 2 Batch C selection and input primitives.

use adoreka_headless::primitives::{
    combobox, field, label, listbox, number_field, otp_input, select, slider, tag_group,
};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    for _ in 0..2 {
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn select_multi_and_group_and_hidden_input_parity() {
    #[component]
    fn SelectApp() -> Element {
        rsx! {
            select::Root::<String> {
                default_open: true,
                default_value: Some("apple".to_string()),
                name: "fruit".to_string(),
                required: true,
                select::Trigger { select::Value {} }
                select::Popup { auto_position: false,
                    select::Group {
                        select::GroupLabel { "Fruits" }
                        select::Item::<String> { index: 0, value: "apple".to_string(), "Apple" }
                        select::Item::<String> { index: 1, value: "banana".to_string(), disabled: true, "Banana" }
                    }
                }
            }
            select::Multi::<String> {
                disabled: true,
                select::Trigger { select::Value {} }
            }
        }
    }

    let html = render(SelectApp);
    assert!(html.contains("type=\"hidden\""));
    assert!(html.contains("name=\"fruit\""));
    assert!(html.contains("required"));
    assert!(html.contains("aria-labelledby="));
    assert!(html.contains("aria-disabled=\"true\""));
    assert!(html.contains("data-disabled"));
}

#[test]
fn combobox_listbox_and_slider_range_parity() {
    #[component]
    fn ComboSliderApp() -> Element {
        rsx! {
            combobox::Root::<String> { default_open: true,
                combobox::Input { placeholder: "Search" }
                combobox::Popup { auto_position: false,
                    combobox::Item::<String> { index: 0, value: "rust".to_string(), "Rust" }
                    combobox::Item::<String> { index: 1, value: "go".to_string(), disabled: true, "Go" }
                    combobox::Empty { "No results" }
                }
            }
            listbox::Root::<String> { multiple: true,
                listbox::OptionItem::<String> { index: 0, value: "one".to_string(), disabled: true, "One" }
            }
            slider::Range { default_value: (20.0, 80.0), disabled: true,
                slider::Track {
                    slider::Indicator { style: "background: blue;" }
                    slider::Thumb { index: 0 }
                    slider::Thumb { index: 1 }
                }
            }
        }
    }

    let html = render(ComboSliderApp);
    assert!(html.contains("aria-haspopup=\"listbox\""));
    assert!(html.contains("autocomplete=\"off\""));
    assert!(html.contains("spellcheck=\"false\""));
    assert!(html.contains("data-highlighted=\"true\""));
    assert!(html.contains("data-selected=\"false\""));
    assert!(html.contains("role=\"group\""));
    assert!(html.contains("aria-valuemax=\"80\""));
    assert!(html.contains("aria-valuemin=\"20\""));
    assert!(html.contains("data-index=\"1\""));
    assert!(html.contains("tabindex=\"-1\""));
    assert!(html.contains("background: blue;"));
}

#[test]
fn tag_group_number_field_otp_field_and_label_parity() {
    #[component]
    fn InputsApp() -> Element {
        rsx! {
            tag_group::Root::<String> { default_value: Some("rust".to_string()),
                tag_group::Label { "Skills" }
                tag_group::List {
                    tag_group::Item::<String> { index: 0, value: "rust".to_string(),
                        "Rust"
                        tag_group::RemoveButton { "x" }
                    }
                    tag_group::Empty { "No tags" }
                }
            }
            tag_group::Root::<String> {
                tag_group::List {
                    tag_group::Empty { "Empty tags" }
                }
            }
            number_field::Root { default_value: 0.0, min: 0.0, max: 10.0, disabled: true,
                number_field::Group {
                    number_field::Decrement { "-" }
                    number_field::Input {}
                    number_field::Increment { "+" }
                }
            }
            otp_input::Root { length: 4, disabled: true,
                otp_input::Group {
                    otp_input::Slot { index: 0 }
                }
            }
            field::Root { invalid: false,
                field::Label { "Email" }
                field::Control {}
                field::Error { "Hidden error" }
            }
            label::Root { html_for: "email-id".to_string(), "Email label" }
        }
    }

    let html = render(InputsApp);
    assert!(html.contains("aria-colcount=\"1\""));
    assert!(html.contains("aria-rowindex=\"1\""));
    assert!(html.contains("aria-colindex=\"1\""));
    assert!(html.contains("data-selected=\"true\""));
    assert!(!html.contains("No tags"));
    assert!(html.contains("Empty tags"));
    assert!(html.contains("aria-disabled=\"true\""));
    assert!(!html.contains("maxlength=\"1\""));
    assert!(!html.contains("Hidden error"));
    assert!(html.contains("for=\"email-id\""));
}
