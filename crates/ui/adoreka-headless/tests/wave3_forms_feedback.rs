//! SSR and reactivity tests for Wave 3A form, theme, loading, and confirm-dialog primitives.

use adoreka_headless::{
    ThemeMode, ThemeToggleVariant, confirm_dialog, field, form_field, loading_state, spinner,
    theme, theme_toggle,
};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_with_effects(app: fn() -> Element, ticks: usize) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    for _ in 0..ticks {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn field_control_wires_describedby_only_when_mounted_and_emits_required() {
    #[component]
    fn BareField() -> Element {
        rsx! {
            field::Root {
                required: true,
                field::Label { "Name" }
                field::Control { placeholder: "Ada" }
            }
        }
    }

    let bare = render_with_effects(BareField, 3);
    assert!(!bare.contains("aria-describedby="), "unexpected dangling describedby: {bare}");
    assert!(bare.contains(r#"aria-required="true""#), "missing aria-required: {bare}");
    assert!(bare.contains("data-required"), "missing data-required: {bare}");

    #[component]
    fn FullField() -> Element {
        rsx! {
            field::Root {
                invalid: true,
                required: true,
                field::Label { "Email" }
                field::Control {
                    r#as: move |attrs: Vec<Attribute>| rsx! { textarea { ..attrs } },
                }
                field::Description { "Work email" }
                field::Error { "Required" }
            }
        }
    }

    let full = render_with_effects(FullField, 3);
    assert!(full.contains("<textarea"), "expected custom element via r#as: {full}");
    assert!(full.contains("aria-describedby=\""), "missing aria-describedby: {full}");
    let desc_id = extract_id_for_slot(&full, "field-description").unwrap_or_default();
    let err_id = extract_id_for_slot(&full, "field-error").unwrap_or_default();
    assert!(!desc_id.is_empty(), "missing field-description id: {full}");
    assert!(!err_id.is_empty(), "missing field-error id: {full}");
    assert!(
        full.contains(&format!(r#"aria-describedby="{desc_id} {err_id}""#)),
        "expected both IDs in aria-describedby ({desc_id}, {err_id}): {full}"
    );

    #[component]
    fn ValidWithHiddenError() -> Element {
        rsx! {
            field::Root {
                invalid: false,
                field::Label { "Bio" }
                field::Control {}
                field::Description { "Short bio" }
                field::Error { "Too long" }
            }
        }
    }

    let valid = render_with_effects(ValidWithHiddenError, 3);
    let bio_desc = extract_id_for_slot(&valid, "field-description").unwrap_or_default();
    assert!(!bio_desc.is_empty(), "missing bio field-description id: {valid}");
    assert!(
        valid.contains(&format!(r#"aria-describedby="{bio_desc}""#)),
        "expected only description ID when valid: {valid}"
    );
    assert!(!valid.contains("Too long"), "error must stay hidden when valid: {valid}");
}

#[test]
fn theme_provider_resolves_mode_and_supports_controlled_mode() {
    #[component]
    fn SystemApp() -> Element {
        rsx! {
            theme::Provider {
                default_mode: ThemeMode::System,
                span { "content" }
            }
        }
    }

    let sys_html = dioxus_ssr::render_element(rsx! { SystemApp {} });
    assert!(sys_html.contains(r#"data-theme="system""#), "unexpected: {sys_html}");
    assert!(sys_html.contains(r#"data-resolved-theme="light""#), "unexpected: {sys_html}");

    #[component]
    fn ControlledApp() -> Element {
        let mode = use_signal(|| Some(ThemeMode::Dark));
        rsx! {
            theme::Provider {
                default_mode: ThemeMode::Light,
                mode: mode(),
                theme_toggle::ThemeToggle { toggle_variant: ThemeToggleVariant::Segmented }
            }
        }
    }

    let ctrl_html = render_with_effects(ControlledApp, 2);
    assert!(ctrl_html.contains(r#"data-theme="dark""#), "unexpected: {ctrl_html}");
    assert!(ctrl_html.contains(r#"data-resolved-theme="dark""#), "unexpected: {ctrl_html}");
    assert!(
        ctrl_html.contains(r#"data-slot="theme-toggle" data-mode="dark""#)
            || (ctrl_html.contains(r#"role="radiogroup""#)
                && ctrl_html.contains(r#"data-mode="dark""#)),
        "expected ThemeToggle to inherit ThemeContext: {ctrl_html}"
    );
}

#[test]
fn theme_toggle_segmented_uses_radiogroup_and_roving_tabindex() {
    #[component]
    fn App() -> Element {
        rsx! {
            theme_toggle::ThemeToggle {
                default_mode: ThemeMode::Dark,
                toggle_variant: ThemeToggleVariant::Segmented,
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(html.contains(r#"role="radiogroup""#), "missing radiogroup role: {html}");
    assert_eq!(html.matches(r#"role="radio""#).count(), 3, "expected 3 radio options: {html}");
    assert_eq!(
        html.matches(r#"aria-checked="true""#).count(),
        1,
        "expected 1 checked option: {html}"
    );
    assert_eq!(
        html.matches(r#"aria-checked="false""#).count(),
        2,
        "expected 2 unchecked options: {html}"
    );
    assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "expected 1 roving tab stop: {html}");
    assert_eq!(
        html.matches(r#"tabindex="-1""#).count(),
        2,
        "expected 2 inactive tab stops: {html}"
    );
}

#[test]
fn spinner_loading_state_and_skeleton_semantics() {
    #[component]
    fn App() -> Element {
        rsx! {
            spinner::Root { label: "Saving" , span { "Please wait" } }
            loading_state::LoadingState { label: "Syncing..." }
            loading_state::Skeleton {
                width: "8rem",
                height: "1rem",
                style: "opacity: 0.5;",
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(html.contains("Please wait"), "spinner must render children: {html}");
    assert!(html.contains(r#"data-slot="loading-state""#), "missing loading-state: {html}");
    assert!(!html.contains("aria-busy"), "loading-state must omit aria-busy: {html}");
    assert!(
        html.contains("width: 8rem; height: 1rem; opacity: 0.5;"),
        "skeleton must merge caller style with dimensions: {html}"
    );
}

#[test]
fn confirm_dialog_alertdialog_focus_target_and_no_backdrop_dismiss() {
    #[component]
    fn App() -> Element {
        rsx! {
            confirm_dialog::ConfirmDialog {
                open: true,
                id: "custom-confirm",
                title: "Delete workspace?",
                description: "This cannot be undone.",
                loading: true,
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(html.contains(r#"id="custom-confirm""#), "caller id must be preserved: {html}");
    assert!(html.contains(r#"role="alertdialog""#), "missing alertdialog role: {html}");
    assert!(html.contains(r#"tabindex="-1""#), "missing tabindex=-1 fallback: {html}");
    assert!(html.contains("data-loading"), "missing data-loading: {html}");
    let src = include_str!("../src/primitives/confirm_dialog.rs");
    let backdrop_section = src
        .split("confirm-dialog-backdrop")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or("");
    assert!(
        !backdrop_section.contains("onclick"),
        "alertdialog backdrop must not dismiss on click: {backdrop_section}"
    );
}

#[test]
fn form_field_wires_hint_and_error_describedby() {
    #[component]
    fn App() -> Element {
        rsx! {
            form_field::FormField {
                for_id: "user-email",
                label: "Email",
                error: "Invalid address",
                input { id: "user-email" }
            }
            form_field::FormField {
                for_id: "user-name",
                label: "Name",
                hint: "Shown publicly",
                input { id: "user-name" }
            }
            form_field::FormField {
                for_id: "user-note",
                label: "Note",
                input { id: "user-note" }
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    let err_id = extract_id_for_slot(&html, "form-field-error").unwrap_or_default();
    let hint_id = extract_id_for_slot(&html, "form-field-hint").unwrap_or_default();
    assert!(!err_id.is_empty(), "missing form-field-error id: {html}");
    assert!(!hint_id.is_empty(), "missing form-field-hint id: {html}");
    assert!(
        html.contains(&format!(r#"aria-describedby="{err_id}""#)),
        "expected error aria-describedby ({err_id}): {html}"
    );
    assert!(
        html.contains(&format!(r#"aria-describedby="{hint_id}""#)),
        "expected hint aria-describedby ({hint_id}): {html}"
    );
    assert!(html.contains(r#"aria-invalid="true""#), "expected aria-invalid=true: {html}");
    assert!(html.contains(r#"aria-invalid="false""#), "expected aria-invalid=false: {html}");
    assert_eq!(
        html.matches("aria-describedby=").count(),
        2,
        "field with neither hint nor error must omit aria-describedby: {html}"
    );
}

fn extract_id_for_slot(html: &str, slot: &str) -> Option<String> {
    let marker = format!(r#"data-slot="{slot}""#);
    let pos = html.find(&marker)?;
    let tag_start = html[..pos].rfind('<')?;
    let tag_end = html[pos..].find('>').map(|i| pos + i)?;
    let tag = &html[tag_start..tag_end];
    let id_start = tag.find(r#"id=""#).map(|i| i + 4)?;
    let id_end = tag[id_start..].find('"').map(|i| id_start + i)?;
    Some(tag[id_start..id_end].to_owned())
}
