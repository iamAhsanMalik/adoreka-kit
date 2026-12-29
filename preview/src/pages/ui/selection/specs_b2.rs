//! Static API specs for Selection & Search (part 2b: Select, `TagGroup`, `TagInput`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const SELECT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Select",
    description: "Accessible single-select (Root) and multi-select (Multi) dropdown with option groups, indicators, typeahead, and Escape dismiss.",
    badge: Some("S / M"),
    styled_code: r#"use adoreka_kit::ui::select;
use dioxus::prelude::*;

#[component]
pub fn RegionSelect() -> Element {
    rsx! {
        select::Root::<String> { open: None, default_value: Some("us-east".to_owned()),
            select::Trigger { aria_label: "Region",
                select::Value { placeholder: "Region" }
                select::Icon { "▾" }
            }
            select::Popup {
                select::Group {
                    select::GroupLabel { "Americas" }
                    select::Item { index: 0, value: "us-east".to_owned(), "US East" select::ItemIndicator { "✓" } }
                    select::Item { index: 1, value: "us-west".to_owned(), "US West" select::ItemIndicator { "✓" } }
                }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::select;
use dioxus::prelude::*;

#[component]
pub fn HeadlessSelect() -> Element {
    rsx! {
        select::Root::<String> { open: None,
            select::Trigger { select::Value { placeholder: "Pick" } }
            select::Popup {
                select::Item { index: 0, value: "us-east".to_owned(), "US East" }
            }
        }
    }
}"#,
    anatomy: "select::Root<T> | select::Multi<T> { Trigger { Value {} Icon {} } Popup { Group { GroupLabel {} Item { ItemIndicator {} } } } }",
    parts: &[
        PartRow {
            name: "select::Root<T> / Multi<T>",
            role: "div",
            desc: "Single or multi-selection state coordinator.",
        },
        PartRow {
            name: "select::Trigger / Value / Icon",
            role: "combobox",
            desc: "Trigger button with aria-haspopup=\"listbox\".",
        },
        PartRow {
            name: "select::Popup / Group / GroupLabel / Item / ItemIndicator",
            role: "listbox/group/option",
            desc: "Grouped options with typeahead.",
        },
    ],
    props: &[
        PropRow {
            name: "default_value",
            ty: "Option<T> / Vec<T>",
            default: "None / []",
            desc: "Initial selection for Root or Multi.",
        },
        PropRow {
            name: "disabled",
            ty: "ReadSignal<bool>",
            default: "false",
            desc: "Disables trigger and options.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-multiple",
        values: "open|closed / selected|unselected",
        target: "select/item",
        desc: "State attributes.",
    }],
    keys: &[KeyRow {
        key: "ArrowDown / ArrowUp / Typeahead / Escape",
        scope: "select",
        behavior: "Opens, navigates, filters, or closes popup.",
    }],
    a11y_notes: "Sets aria-haspopup=\"listbox\", aria-multiselectable, and roving tabindex on options.",
};

pub const TAG_GROUP_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Tag Group",
    description: "Accessible single- or multi-select tag list supporting roving Arrow navigation, Backspace/Delete removal, and explicit remove buttons.",
    badge: Some("Roving"),
    styled_code: r#"use adoreka_kit::ui::tag_group;
use dioxus::prelude::*;

#[component]
pub fn TopicsTagGroup() -> Element {
    let mut tags = use_signal(|| vec!["Rust".to_owned(), "Dioxus".to_owned()]);
    rsx! {
        tag_group::Multi::<String> {
            default_value: vec!["Rust".to_owned()],
            tag_group::Label { "Active Topics" }
            tag_group::List {
                for (idx, item) in tags.read().iter().enumerate() {
                    tag_group::Item { key: "{item}", index: idx, value: item.clone(), "{item}" }
                }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::tag_group;
use dioxus::prelude::*;

#[component]
pub fn HeadlessTagGroup() -> Element {
    rsx! {
        tag_group::Multi::<String> {
            tag_group::Label { "Topics" }
            tag_group::List {
                tag_group::Item { index: 0, value: "Rust".to_owned(), "Rust" }
            }
        }
    }
}"#,
    anatomy: "tag_group::Root<T> | Multi<T> { Label {} List { Item { RemoveButton {} } Empty {} } }",
    parts: &[
        PartRow {
            name: "tag_group::Root / Multi",
            role: "div",
            desc: "Selection and removal context.",
        },
        PartRow {
            name: "tag_group::Label / List / Item / RemoveButton / Empty",
            role: "grid/row/gridcell/button",
            desc: "Accessible removable tag items.",
        },
    ],
    props: &[PropRow {
        name: "on_remove",
        ty: "Callback<T>",
        default: "noop",
        desc: "Fires on Backspace/Delete or button click.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-multiple",
        values: "selected|unselected",
        target: "tag-group/item",
        desc: "Selection state.",
    }],
    keys: &[KeyRow {
        key: "Arrows / Backspace / Delete",
        scope: "tag-group-item",
        behavior: "Navigates or removes focused tag.",
    }],
    a11y_notes: "Links Label to List via aria-labelledby and gives RemoveButton an explicit aria-label.",
};

pub const TAG_INPUT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Tag Input",
    description: "Interactive chip entry control supporting Enter/comma commit, case-insensitive duplicate gating, max_tags limit, and Backspace pop.",
    badge: Some("Chips"),
    styled_code: r#"use adoreka_kit::ui::tag_input::TagInput;
use dioxus::prelude::*;

#[component]
pub fn KeywordsTagInput() -> Element {
    let mut tags = use_signal(|| vec!["dioxus".to_owned(), "headless".to_owned()]);
    rsx! {
        TagInput {
            tags: tags.read().clone(),
            max_tags: Some(5),
            placeholder: "Add tag (Enter or comma)…",
            on_add: move |t: String| tags.with_mut(|v| v.push(t)),
            on_remove: move |i: usize| tags.with_mut(|v| if i < v.len() { v.remove(i); }),
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::tag_input::TagInput;
use dioxus::prelude::*;

#[component]
pub fn HeadlessTagInput() -> Element {
    let mut tags = use_signal(|| vec!["dioxus".to_owned()]);
    rsx! {
        TagInput {
            tags: tags.read().clone(),
            on_add: move |t| tags.with_mut(|v| v.push(t)),
            on_remove: move |i| tags.with_mut(|v| if i < v.len() { v.remove(i); }),
        }
    }
}"#,
    anatomy: "TagInput { tags, placeholder, disabled, max_tags, allow_duplicates, on_add, on_remove }",
    parts: &[PartRow {
        name: "TagInput",
        role: "ul/input",
        desc: "Tag chip list and text entry control.",
    }],
    props: &[
        PropRow {
            name: "max_tags",
            ty: "Option<usize>",
            default: "None",
            desc: "Disables input once limit reached.",
        },
        PropRow {
            name: "allow_duplicates",
            ty: "bool",
            default: "false",
            desc: "Permits duplicate chips when true.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-limit-reached / data-disabled",
        values: "present",
        target: "tag-input",
        desc: "Validation state flags.",
    }],
    keys: &[
        KeyRow {
            key: "Enter / Comma",
            scope: "tag-input-control",
            behavior: "Validates and appends draft tag.",
        },
        KeyRow { key: "Backspace", scope: "empty input", behavior: "Removes the last tag chip." },
    ],
    a11y_notes: "Each chip remove button carries a descriptive aria-label naming the tag.",
};
