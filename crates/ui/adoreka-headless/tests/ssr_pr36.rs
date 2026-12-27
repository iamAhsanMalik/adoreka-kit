//! SSR smoke tests for PR #36 UI overlay fixes, `pagination`, aliases, and new props.

use adoreka_headless::{Menu, Pagination, combobox, context_menu, hover_card, pagination, select};
use dioxus::prelude::*;

#[test]
fn ssr_renders_pagination_and_aliases() {
    #[component]
    fn Demo() -> Element {
        let tokens = pagination::pagination_pages(4, 10, 1);
        rsx! {
            Pagination::Root {
                Pagination::Content {
                    Pagination::Item { Pagination::Previous { disabled: false } }
                    for (i, tok) in tokens.into_iter().enumerate() {
                        Pagination::Item { key: "{i}",
                            match tok {
                                pagination::PaginationToken::Page(p) => rsx! {
                                    Pagination::Link { active: p == 4, "{p}" }
                                },
                                pagination::PaginationToken::Ellipsis => rsx! {
                                    Pagination::Ellipsis {}
                                },
                            }
                        }
                    }
                    Pagination::Item { Pagination::Next { disabled: false } }
                }
            }
            Menu::Root { default_open: true,
                Menu::Trigger { "Open" }
                Menu::Content {
                    Menu::Item { index: 0, value: "edit".to_string(), "Edit" }
                }
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { Demo {} });
    assert!(html.contains("data-slot=\"pagination\""));
    assert!(html.contains("aria-current=\"page\""));
    assert!(html.contains("data-slot=\"pagination-ellipsis\""));
    assert!(html.contains("data-slot=\"dropdown-menu-popup\""));
}

#[test]
fn ssr_renders_hover_card_context_menu_select_and_combobox_updates() {
    #[component]
    fn Demo() -> Element {
        rsx! {
            hover_card::Root { default_open: true,
                hover_card::Trigger { "Info" }
                hover_card::Popup { "Card details" }
            }
            context_menu::Root { default_open: true,
                context_menu::Trigger { "Area" }
                context_menu::Popup {
                    context_menu::Item { index: 0, "Copy" }
                }
            }
            select::Root::<String> { default_value: Some("Beta".to_string()),
                select::Trigger { select::Value {} }
                select::Popup {
                    select::Item { index: 0, value: "Alpha".to_string(), "Alpha" }
                    select::Item { index: 1, value: "Beta".to_string(), "Beta" }
                }
            }
            combobox::Root::<String> { default_open: true, default_value: Some("Rust".to_string()),
                combobox::Input { placeholder: "Pick" }
                combobox::Popup {
                    combobox::Item { index: 0, value: "Rust".to_string(), "Rust" }
                    combobox::Item { index: 1, value: "Rusty".to_string(), disabled: true, "Rusty" }
                }
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { Demo {} });
    assert!(html.contains("data-slot=\"hover-card-popup\""));
    assert!(html.contains("data-slot=\"context-menu-popup\""));
    assert!(html.contains("Beta"));
    assert!(html.contains("data-disabled"));
}
