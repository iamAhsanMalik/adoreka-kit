//! Headless and styled Rust code snippets for the UI pillar docs hub.

/// Styled core controls snippet.
pub const UI_CORE_STYLED_SNIPPET: &str = r#"use adoreka_components::{
    AdorekaStyles, AdorekaTheme, Badge, BadgeVariant, Button, ButtonVariant,
    Card, CardContent, CardDescription, CardHeader, CardTitle, UiDensity,
};
use adoreka_kit::ui::{ThemeMode, copy_button, empty_state};
use dioxus::prelude::*;

#[component]
fn CoreControls() -> Element {
    rsx! {
        AdorekaStyles {}
        AdorekaTheme { theme: ThemeMode::Light, density: UiDensity::Comfortable,
            Card {
                CardHeader {
                    CardTitle { "Release Ready" }
                    CardDescription { "106 headless primitives + opt-in layered CSS" }
                }
                CardContent {
                    Badge { variant: BadgeVariant::Success, dot: true, "WCAG 2.2 AA" }
                    Button { variant: ButtonVariant::Primary, "Deploy" }
                    copy_button::CopyButton { text: "cargo add adoreka-kit --no-default-features --features ui-full" }
                }
            }
            empty_state::EmptyState { title: "No pending alerts" }
        }
    }
}"#;

/// Headless core controls snippet (zero CSS overhead).
pub const UI_CORE_HEADLESS_SNIPPET: &str = r#"use adoreka_kit::ui::{copy_button, empty_state, loading_state, split_button};
use dioxus::prelude::*;

#[component]
fn HeadlessControls() -> Element {
    rsx! {
        copy_button::CopyButton { text: "cargo add adoreka-kit --no-default-features --features ui" }
        split_button::SplitButton {
            label: "Publish",
            items: vec![split_button::SplitButtonItem::new("draft", "Save draft")],
        }
        loading_state::LoadingState { label: "Syncing..." }
        empty_state::EmptyState { title: "All clear" }
    }
}"#;

/// Styled forms & filter toolbar snippet.
pub const UI_FORMS_STYLED_SNIPPET: &str = r#"use adoreka_components::{AdorekaStyles, AdorekaTheme, Input};
use adoreka_kit::ui::{choice_cards, form_field, password_input, tag_input};
use dioxus::prelude::*;

#[component]
fn FormsDemo() -> Element {
    rsx! {
        AdorekaStyles {}
        AdorekaTheme {
            form_field::FormField {
                for_id: "email",
                label: "Work email",
                required: true,
                Input { id: "email", placeholder: "you@example.com" }
            }
            password_input::PasswordInput { show_strength: true }
            choice_cards::ChoiceCards {
                value: "pro",
                options: vec![
                    choice_cards::ChoiceCardOption::new("starter", "Starter"),
                    choice_cards::ChoiceCardOption::new("pro", "Pro"),
                ],
            }
            tag_input::TagInput { tags: vec!["rust".to_owned(), "dioxus".to_owned()] }
        }
    }
}"#;

/// Headless forms & filter toolbar snippet.
pub const UI_FORMS_HEADLESS_SNIPPET: &str = r#"use adoreka_kit::ui::{filter_toolbar, language_switcher, table_pagination, tag_input};
use dioxus::prelude::*;

#[component]
fn HeadlessForms() -> Element {
    rsx! {
        filter_toolbar::FilterToolbar {
            query: "",
            primary_items: vec![filter_toolbar::FilterPillOption::new("all", "All")],
            active_primary: "all",
        }
        tag_input::TagInput { tags: vec!["accessibility".to_owned()] }
        table_pagination::TablePaginationBar { page: 1, page_size: 10, total_items: 48 }
        language_switcher::LanguageSwitcher { value: "en" }
    }
}"#;

/// Styled enterprise & app-shell snippet.
pub const UI_ENTERPRISE_STYLED_SNIPPET: &str = r#"use adoreka_components::{AdorekaStyles, AdorekaTheme};
use adoreka_kit::ui::{code_block, pricing, stat_card, timeline};
use dioxus::prelude::*;

#[component]
fn EnterpriseDemo() -> Element {
    rsx! {
        AdorekaStyles {}
        AdorekaTheme {
            stat_card::StatCard {
                label: "P99 Latency",
                value: "14ms",
                delta: "-3ms",
                trend: stat_card::StatTrend::Up,
                sparkline: vec![20.0, 18.0, 16.0, 14.0],
            }
            timeline::Timeline {
                items: vec![timeline::TimelineItem::new("1", "Deployed", "2m ago")],
            }
            pricing::PricingCard {
                tier: pricing::PricingTier::new("team", "Team", "$29", "$24"),
            }
            code_block::CodeBlock { code: "let ready = true;", language: "rust" }
        }
    }
}"#;

/// Headless enterprise & app-shell snippet.
pub const UI_ENTERPRISE_HEADLESS_SNIPPET: &str = r#"use adoreka_kit::ui::{command_palette, confirm_dialog, notifications, user_menu};
use dioxus::prelude::*;

#[component]
fn HeadlessShell() -> Element {
    rsx! {
        notifications::NotificationPopover {
            items: vec![notifications::NotificationItem::new("1", "Build green", "Now")],
        }
        user_menu::UserMenu {
            profile: user_menu::UserProfileInfo::new("Ada Lovelace", "ada@example.com"),
        }
        confirm_dialog::ConfirmDialog { open: false, title: "Archive workspace?" }
        command_palette::CommandPaletteFrame { open: false, items: vec![] }
    }
}"#;
