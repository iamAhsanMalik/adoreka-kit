//! UI Pillar Page 2: Interactive forms, choice cards, tags, filters, and pagination.

use adoreka_kit::styled::{AdorekaStyles, AdorekaTheme, Input, Textarea, UiDensity};
use adoreka_kit::ui::{
    ThemeMode, choice_cards, filter_toolbar, form_field, language_switcher, password_input,
    table_pagination, tag_input,
};
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::ui_data::snippets::{UI_FORMS_HEADLESS_SNIPPET, UI_FORMS_STYLED_SNIPPET};

/// Interactive forms and filtering showcase with live `[Headless | Styled]` toggle.
#[component]
pub fn UiFormsPage() -> Element {
    let mut styled = use_signal(|| true);
    let email = use_signal(String::new);
    let notes = use_signal(String::new);
    let secret_draft = use_signal(String::new);
    let selected_plan = use_signal(|| "pro".to_owned());
    let tags = use_signal(|| vec!["rust".to_owned(), "dioxus".to_owned()]);
    let query = use_signal(String::new);
    let active_filter = use_signal(|| "all".to_owned());
    let page = use_signal(|| 1usize);
    let locale = use_signal(|| "en".to_owned());

    let is_styled = *styled.read();
    let sample_form = render_form_demos(
        email,
        notes,
        secret_draft,
        selected_plan,
        tags,
        query,
        active_filter,
        page,
        locale,
    );

    rsx! {
        section { id: "ui-forms-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "UI Pillar · Forms & Filters",
                title: "Forms, Pickers & Filters",
                description: "Accessible form wrappers, strength meters, roving-tabindex choice cards, tag inputs, filter toolbars, pagination bars, and RTL-aware language switching.",
            }
        }

        section { id: "ui-forms-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Interactive Forms & Data Controls",
                code: UI_FORMS_STYLED_SNIPPET,
                headless_code: Some(UI_FORMS_HEADLESS_SNIPPET),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                if is_styled {
                    AdorekaStyles {}
                    AdorekaTheme {
                        theme: ThemeMode::Light,
                        density: UiDensity::Comfortable,
                        style: "width: 100%; padding: 1.25rem; border-radius: 8px; display: flex; flex-direction: column; gap: 1rem;",
                        {sample_form}
                    }
                } else {
                    div {
                        style: "width: 100%; display: flex; flex-direction: column; gap: 1rem;",
                        {sample_form}
                    }
                }
            }
        }
    }
}

// Nine reactive signal handles keep the interactive demo self-contained without a wrapper struct.
#[allow(clippy::too_many_arguments)]
fn render_form_demos(
    mut email: Signal<String>,
    mut notes: Signal<String>,
    mut secret_draft: Signal<String>,
    mut selected_plan: Signal<String>,
    mut tags: Signal<Vec<String>>,
    mut query: Signal<String>,
    mut active_filter: Signal<String>,
    mut page: Signal<usize>,
    mut locale: Signal<String>,
) -> Element {
    let notes_len = notes.read().chars().count();
    let email_val = email.read().clone();
    let email_err = (!email_val.is_empty() && !email_val.contains('@'))
        .then(|| "Enter a valid email address.".to_owned());

    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 1rem;",
            form_field::FormField {
                for_id: "demo-email",
                label: "Work email",
                required: true,
                hint: "Used for workspace alerts.",
                error: email_err.clone(),
                Input {
                    id: "demo-email",
                    r#type: "email",
                    value: email_val,
                    invalid: email_err.is_some(),
                    placeholder: "you@example.com",
                    oninput: move |val| email.set(val),
                }
            }
            form_field::FormField {
                for_id: "demo-pass",
                label: "Access phrase",
                hint: "Type 8+ mixed characters to score Strong.",
                password_input::PasswordInput {
                    id: "demo-pass",
                    value: secret_draft.read().clone(),
                    show_strength: true,
                    on_input: move |val| secret_draft.set(val),
                }
            }
        }
        form_field::FormField {
            for_id: "demo-notes",
            label: "Release notes",
            character_count: (notes_len, Some(160)),
            Textarea {
                id: "demo-notes",
                value: notes.read().clone(),
                placeholder: "Summarize highlights...",
                oninput: move |val| notes.set(val),
            }
        }
        choice_cards::ChoiceCards {
            aria_label: "Workspace tier",
            value: selected_plan.read().clone(),
            columns: 3,
            options: vec![
                choice_cards::ChoiceCardOption::new("hobby", "Hobby")
                    .description("Personal projects"),
                choice_cards::ChoiceCardOption::new("pro", "Pro")
                    .badge("Popular")
                    .description("Small product teams"),
                choice_cards::ChoiceCardOption::new("enterprise", "Enterprise")
                    .description("SSO & audit controls"),
            ],
            on_change: move |next| selected_plan.set(next),
        }
        tag_input::TagInput {
            tags: tags.read().clone(),
            max_tags: Some(6),
            on_add: move |tag| tags.with_mut(|list| list.push(tag)),
            on_remove: move |idx| tags.with_mut(|list| {
                if idx < list.len() {
                    list.remove(idx);
                }
            }),
        }
        filter_toolbar::FilterToolbar {
            query: query.read().clone(),
            on_query_change: move |val| query.set(val),
            primary_items: vec![
                filter_toolbar::FilterPillOption::new("all", "All"),
                filter_toolbar::FilterPillOption::new("active", "Active"),
                filter_toolbar::FilterPillOption::new("archived", "Archived"),
            ],
            active_primary: active_filter.read().clone(),
            on_primary_change: move |next| active_filter.set(next),
            right_clusters: Some(rsx! {
                language_switcher::LanguageSwitcher {
                    value: locale.read().clone(),
                    on_change: move |opt: language_switcher::LanguageOption| locale.set(opt.code),
                }
            }),
        }
        table_pagination::TablePaginationBar {
            page: *page.read(),
            page_size: 10,
            total_items: 48,
            on_page_change: move |next| page.set(next),
        }
    }
}
