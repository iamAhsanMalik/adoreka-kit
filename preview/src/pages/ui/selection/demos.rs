//! Live interactive demos for the other 8 Selection & Search primitives.

use adoreka_kit::ui::{
    combobox, command, file_dropzone, filter_toolbar, listbox, select, tag_group, tag_input,
};
use dioxus::prelude::*;

pub fn render_combobox(_s: bool) -> Element {
    rsx! { ComboboxDemo {} }
}

#[component]
fn ComboboxDemo() -> Element {
    let mut picked = use_signal(|| "Dioxus 0.8".to_owned());
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.5rem; max-width: 18rem;",
            span { style: "font-size: 0.78rem; font-weight: 500;", "Framework" }
            combobox::Root::<String> {
                open: None,
                default_open: true,
                default_value: Some("Dioxus 0.8".to_owned()),
                on_value_change: move |v: String| picked.set(v),
                combobox::Input { placeholder: "Pick framework…" }
                combobox::Popup {
                    for (idx, item) in ["Dioxus 0.8", "Rust 2024", "WebAssembly"].iter().enumerate() {
                        combobox::Item { key: "{item}", index: idx, value: (*item).to_owned(),
                            combobox::ItemIndicator { "✓" }
                            "{item}"
                        }
                    }
                    combobox::Item {
                        index: 3,
                        value: "Legacy".to_owned(),
                        disabled: true,
                        combobox::ItemIndicator { "✓" }
                        "Legacy (Disabled)"
                    }
                }
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Selected: {picked.read()}" }
        }
    }
}

pub fn render_command(_s: bool) -> Element {
    rsx! { CommandDemo {} }
}

#[component]
fn CommandDemo() -> Element {
    let mut last = use_signal(|| "Ready".to_owned());
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.5rem; max-width: 22rem;",
            command::Root { on_select: move |v: String| last.set(format!("Ran: {v}")),
                command::Input { placeholder: "Type a command…" }
                command::List {
                    command::Group {
                        command::GroupLabel { "Actions" }
                        command::Item { index: 0, value: "new-chart".to_owned(), "New Chart" }
                        command::Item { index: 1, value: "export-csv".to_owned(), "Export CSV" }
                    }
                    command::Separator {}
                    command::Group {
                        command::GroupLabel { "Settings" }
                        command::Item { index: 2, value: "toggle-theme".to_owned(), "Toggle Theme" }
                        command::Item { index: 3, value: "disabled".to_owned(), disabled: true, "Disabled Command" }
                    }
                }
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "{last.read()}" }
        }
    }
}

pub fn render_file_dropzone(_s: bool) -> Element {
    rsx! { FileDropzoneDemo {} }
}

#[component]
fn FileDropzoneDemo() -> Element {
    let mut files = use_signal(|| {
        vec![
            file_dropzone::DropzoneFile::new("metrics.csv")
                .size_label("1.4 MB")
                .status(file_dropzone::DropzoneFileStatus::Uploaded),
            file_dropzone::DropzoneFile::new("schema.json")
                .size_label("42 KB")
                .status(file_dropzone::DropzoneFileStatus::Uploading),
            file_dropzone::DropzoneFile::new("notes.json")
                .size_label("18 KB")
                .status(file_dropzone::DropzoneFileStatus::Queued),
            file_dropzone::DropzoneFile::new("bad.bin")
                .size_label("8 MB")
                .status(file_dropzone::DropzoneFileStatus::Error),
        ]
    });
    rsx! {
        file_dropzone::FileDropzone {
            title: "Drop CSV or JSON datasets here",
            hint: "Max 25 MB per file",
            accept: ".csv,.json",
            files: files.read().clone(),
            on_files_selected: move |names: Vec<String>| {
                files.with_mut(|list| {
                    for name in names {
                        list.push(file_dropzone::DropzoneFile::new(name));
                    }
                });
            },
            on_remove_file: move |idx: usize| {
                files.with_mut(|list| {
                    if idx < list.len() {
                        list.remove(idx);
                    }
                });
            },
        }
    }
}

pub fn render_filter_toolbar(_s: bool) -> Element {
    rsx! { FilterToolbarDemo {} }
}

#[component]
fn FilterToolbarDemo() -> Element {
    let mut query = use_signal(String::new);
    let mut primary = use_signal(|| "all".to_owned());
    let mut category = use_signal(|| "ui".to_owned());
    rsx! {
        filter_toolbar::FilterToolbar {
            query: query.read().clone(),
            on_query_change: move |v: String| query.set(v),
            search_placeholder: "Filter primitives…",
            primary_items: vec![
                filter_toolbar::FilterPillOption::new("all", "All"),
                filter_toolbar::FilterPillOption::new("stable", "Stable"),
                filter_toolbar::FilterPillOption::new("beta", "Beta"),
            ],
            active_primary: primary.read().clone(),
            on_primary_change: move |v: String| primary.set(v),
            category_items: vec![
                filter_toolbar::FilterPillOption::new("ui", "UI"),
                filter_toolbar::FilterPillOption::new("charts", "Charts"),
                filter_toolbar::FilterPillOption::new("grid", "Data Grid"),
            ],
            active_category: category.read().clone(),
            on_category_change: move |v: String| category.set(v),
        }
    }
}

pub fn render_listbox(_s: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1rem;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;", "Single Select · Vertical" }
                listbox::Root::<String> { aria_label: "Greek letters", default_value: vec!["b".to_owned()],
                    listbox::Option { index: 0, value: "a".to_owned(), "Alpha" }
                    listbox::Option { index: 1, value: "b".to_owned(), "Beta" }
                    listbox::Option { index: 2, value: "c".to_owned(), disabled: true, "Gamma (Disabled)" }
                }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;", "Multi Select · Horizontal" }
                listbox::Root::<String> { aria_label: "Colors", multiple: true, horizontal: true, default_value: vec!["r".to_owned(), "g".to_owned()],
                    listbox::Option { index: 0, value: "r".to_owned(), "Red" }
                    listbox::Option { index: 1, value: "g".to_owned(), "Green" }
                    listbox::Option { index: 2, value: "b".to_owned(), "Blue" }
                }
            }
        }
    }
}

pub fn render_select(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1.5rem; align-items: flex-start;",
            div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Single Select (select::Root)" }
                select::Root::<String> { open: None, default_value: Some("us-east".to_owned()),
                select::Trigger { aria_label: "Region", select::Value { placeholder: "Region" } select::Icon { "▾" } }
                select::Popup {
                    select::Group {
                        select::GroupLabel { "Americas" }
                        select::Item { index: 0, value: "us-east".to_owned(), "US East" select::ItemIndicator { "✓" } }
                        select::Item { index: 1, value: "us-west".to_owned(), "US West" select::ItemIndicator { "✓" } }
                    }
                    select::Group {
                        select::GroupLabel { "Europe" }
                        select::Item { index: 2, value: "eu-central".to_owned(), "EU Central" select::ItemIndicator { "✓" } }
                    }
                }
            }
            }
            div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Multi Select (select::Multi)" }
                select::Multi::<String> { default_value: vec!["rust".to_owned()],
                select::Trigger { aria_label: "Tags", select::Value { placeholder: "Tags" } select::Icon { "▾" } }
                select::Popup {
                    select::Item { index: 0, value: "rust".to_owned(), "Rust" select::ItemIndicator { "✓" } }
                    select::Item { index: 1, value: "wasm".to_owned(), "WASM" select::ItemIndicator { "✓" } }
                    select::Item { index: 2, value: "aria".to_owned(), "ARIA" select::ItemIndicator { "✓" } }
                }
            }
            }
        }
    }
}

pub fn render_tag_group(_s: bool) -> Element {
    rsx! { TagGroupDemo {} }
}

#[component]
fn TagGroupDemo() -> Element {
    let mut tags =
        use_signal(|| vec!["Rust".to_owned(), "Dioxus".to_owned(), "WCAG 2.2".to_owned()]);
    let list = tags.read().clone();
    rsx! {
        tag_group::Multi::<String> {
            default_value: vec!["Rust".to_owned()],
            on_remove: move |target: String| tags.with_mut(|v| v.retain(|t| t != &target)),
            tag_group::Label { "Active Topics" }
            tag_group::List {
                if list.is_empty() {
                    tag_group::Empty { "All topics removed." }
                } else {
                    for (idx, item) in list.iter().enumerate() {
                        {
                            let val = item.clone();
                            let rm = item.clone();
                            rsx! {
                                tag_group::Item { key: "{item}", index: idx, value: val,
                                    "{item}"
                                    tag_group::RemoveButton {
                                        aria_label: "Remove {item}",
                                        on_remove: move |()| tags.with_mut(|v| v.retain(|t| t != &rm)),
                                        "×"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn render_tag_input(_s: bool) -> Element {
    rsx! { TagInputDemo {} }
}

#[component]
fn TagInputDemo() -> Element {
    let mut tags = use_signal(|| vec!["dioxus".to_owned(), "headless".to_owned()]);
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.35rem; max-width: 24rem; width: 100%;",
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);",
                "Keywords ({tags.read().len()}/5)"
            }
            tag_input::TagInput {
                tags: tags.read().clone(),
                max_tags: Some(5),
                placeholder: "Add tag (Enter or comma)…",
                on_add: move |t: String| tags.with_mut(|v| v.push(t)),
                on_remove: move |i: usize| {
                    tags.with_mut(|v| {
                        if i < v.len() {
                            v.remove(i);
                        }
                    });
                },
            }
        }
    }
}
