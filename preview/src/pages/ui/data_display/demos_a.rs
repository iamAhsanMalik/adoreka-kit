//! Live interactive demos for Data Display (part 1: first 8 primitives).

use adoreka_kit::ui::code_block::CodeBlock;
use adoreka_kit::ui::diff::{self, DiffMode, compute_line_diff};
use adoreka_kit::ui::{avatar, description_list, drag_and_drop_list, kbd, list, markdown};
use dioxus::prelude::*;

const AVATAR_SVG: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='64' height='64' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' rx='32' fill='%232563eb'/%3E%3Ctext x='50%25' y='54%25' text-anchor='middle' dominant-baseline='middle' fill='%23ffffff' font-family='sans-serif' font-size='24' font-weight='600'%3EAK%3C/text%3E%3C/svg%3E";

pub fn render_avatar(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; align-items: center; gap: 1rem; flex-wrap: wrap;",
            avatar::Root {
                avatar::Image { src: AVATAR_SVG.to_owned(), alt: "Adoreka Kit user avatar".to_owned() }
                avatar::Fallback { "AK" }
            }
            avatar::Root {
                avatar::Fallback { "MA" }
            }
            avatar::Root {
                avatar::Fallback { "DX" }
            }
        }
    }
}

pub fn render_code_block(_s: bool) -> Element {
    let snippet = "use adoreka_kit::ui::code_block::CodeBlock;\n\nrsx! {\n    CodeBlock {\n        title: Some(\"main.rs\".into()),\n        language: Some(\"rust\".into()),\n        show_line_numbers: true,\n        copyable: true,\n    }\n}";
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            CodeBlock {
                code: snippet.to_owned(),
                language: Some("rust".to_owned()),
                title: Some("With line numbers & copy".to_owned()),
                show_line_numbers: true,
                copyable: true,
            }
            CodeBlock {
                code: "cargo xtask pre-pr".to_owned(),
                language: Some("shell".to_owned()),
                title: Some("Minimal command".to_owned()),
                show_line_numbers: false,
                copyable: false,
            }
        }
    }
}

pub fn render_description_list(_s: bool) -> Element {
    rsx! {
        description_list::Root {
            description_list::Item {
                description_list::Term { "Framework" }
                description_list::Details { "Dioxus 0.8 (pure Rust RSX)" }
            }
            description_list::Item {
                description_list::Term { "Architecture" }
                description_list::Details { "Headless-first, opt-in layered CSS" }
            }
            description_list::Item {
                description_list::Term { "Accessibility" }
                description_list::Details { "WAI-ARIA & WCAG 2.2 AA verified" }
            }
        }
    }
}

pub fn render_diff(_s: bool) -> Element {
    rsx! { DiffDemo {} }
}

#[component]
fn DiffDemo() -> Element {
    let mut mode = use_signal(|| DiffMode::Unified);
    let original = "fn greet() {\n    println!(\"hello\");\n}\n";
    let modified = "fn greet(name: &str) {\n    println!(\"hello, {name}\");\n}\n";
    let lines = compute_line_diff(original, modified);
    let current = *mode.read();

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
            div { style: "display: flex; gap: 0.5rem; align-items: center;",
                button {
                    r#type: "button",
                    "data-slot": "button",
                    "data-variant": if current == DiffMode::Unified { "primary" } else { "outline" },
                    "data-size": "sm",
                    onclick: move |_| mode.set(DiffMode::Unified),
                    "Unified"
                }
                button {
                    r#type: "button",
                    "data-slot": "button",
                    "data-variant": if current == DiffMode::Split { "primary" } else { "outline" },
                    "data-size": "sm",
                    onclick: move |_| mode.set(DiffMode::Split),
                    "Split"
                }
            }
            diff::Root {
                original: original.to_owned(),
                modified: modified.to_owned(),
                mode: Some(current),
                on_mode_change: move |next| mode.set(next),
                diff::Header {
                    diff::Title { "src/main.rs" }
                    diff::Stats {}
                    diff::ModeToggle {}
                }
                diff::Body { lines }
            }
        }
    }
}

pub fn render_dnd_list(_s: bool) -> Element {
    rsx! { DndListDemo {} }
}

#[component]
fn DndListDemo() -> Element {
    let initial = vec![
        "Design tokens".to_owned(),
        "Headless primitives".to_owned(),
        "ARIA keyboard specs".to_owned(),
        "Playwright Axe sweep".to_owned(),
    ];
    let mut order = use_signal(|| initial.clone());
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
            drag_and_drop_list::Root {
                default_items: initial,
                on_reorder: move |next| order.set(next),
                drag_and_drop_list::Instructions {
                    "Focus an item, press Space to grab, ArrowUp/ArrowDown to move, Space to drop."
                }
                drag_and_drop_list::LiveRegion {}
                drag_and_drop_list::Items {
                    aria_label: "Priority checklist".to_owned(),
                    for (idx, item) in order.read().iter().enumerate() {
                        Fragment { key: "{idx}-{item}",
                            drag_and_drop_list::DropIndicator { active: false }
                            drag_and_drop_list::Item { index: idx, "{item}" }
                        }
                    }
                }
            }
        }
    }
}

pub fn render_kbd(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; align-items: center; gap: 1rem; flex-wrap: wrap;",
            kbd::Group {
                kbd::Root { "Ctrl" }
                span { "+" }
                kbd::Root { "K" }
            }
            kbd::Group {
                kbd::Root { "Shift" }
                span { "+" }
                kbd::Root { "Alt" }
                span { "+" }
                kbd::Root { "P" }
            }
            kbd::Root { "Esc" }
        }
    }
}

pub fn render_list(_s: bool) -> Element {
    rsx! {
        list::Root {
            default_query: String::new(),
            list::Search {
                placeholder: "Filter modules…".to_owned(),
                aria_label: "Filter modules".to_owned(),
            }
            list::Content {
                list::Section {
                    list::SectionHeader { "Core" }
                    list::Item { filter_text: Some("charts svg canvas".to_owned()), "Charts Engine" }
                    list::Item { filter_text: Some("data grid table".to_owned()), "Data Grid" }
                    list::Item { filter_text: Some("ui primitives aria".to_owned()), "UI Primitives" }
                    list::SectionFooter { "3 modules" }
                }
            }
            list::Empty { "No matching modules." }
        }
    }
}

pub fn render_markdown(_s: bool) -> Element {
    let source = "# Release Notes\n\nRendered via **safe RSX** with *zero* raw HTML injection.\n\n- Pure Rust parser\n- Zero `document::eval`\n- Full keyboard accessibility\n";
    rsx! {
        markdown::Root { source: source.to_owned() }
    }
}
