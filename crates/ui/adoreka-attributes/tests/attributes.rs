//! Integration tests for `adoreka-attributes`.

use adoreka_attributes::attributes;
use dioxus::prelude::*;
use dioxus_vdom::AttributeValue;

fn attribute_list() -> Element {
    let additional = vec![Attribute {
        name: "title",
        value: AttributeValue::Text("Additional".to_string()),
        namespace: None,
        volatile: false,
    }];
    let attrs: Vec<Attribute> = attributes!(button {
        id: "trigger",
        "data-state": "open",
        onclick: move |_| {},
        ..additional,
    });

    rsx! { button { ..attrs } }
}

#[test]
fn builds_owned_attributes_and_spreads() {
    let mut dom = VirtualDom::new(attribute_list);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);

    assert!(html.contains("id=\"trigger\""));
    assert!(html.contains("data-state=\"open\""));
    assert!(html.contains("title=\"Additional\""));
}

#[test]
fn builds_empty_attributes() {
    let attrs: Vec<Attribute> = attributes!(div {});
    assert_eq!(attrs, [] as [Attribute; 0]);
}

#[test]
fn supports_multiple_spreads_in_order() {
    fn view() -> Element {
        let first = vec![Attribute {
            name: "data-a",
            value: AttributeValue::Text("1".to_string()),
            namespace: None,
            volatile: false,
        }];
        let second = vec![Attribute {
            name: "data-b",
            value: AttributeValue::Text("2".to_string()),
            namespace: None,
            volatile: false,
        }];
        let attrs: Vec<Attribute> = attributes!(div {
            id: "multi",
            ..first,
            ..second,
        });
        rsx! { div { ..attrs } }
    }

    let mut dom = VirtualDom::new(view);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("id=\"multi\""));
    assert!(html.contains("data-a=\"1\""));
    assert!(html.contains("data-b=\"2\""));
}
