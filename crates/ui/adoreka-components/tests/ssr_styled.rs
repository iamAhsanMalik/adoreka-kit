//! SSR and stylesheet contract tests for `adoreka-components`.

use adoreka_components::{
    AdorekaStyles, AdorekaTheme, Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant,
    CORE_CSS, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, CardVariant,
    DATA_CSS, ENTERPRISE_CSS, IconButton, Input, InputSize, NAVIGATION_CSS, TOKENS_CSS, Textarea,
    UiDensity,
};
use adoreka_headless::ThemeMode;
use dioxus::prelude::*;

#[test]
fn layered_stylesheets_enforce_zero_important_and_layer_order() {
    for sheet in [TOKENS_CSS, CORE_CSS, NAVIGATION_CSS, DATA_CSS, ENTERPRISE_CSS] {
        assert!(sheet.contains("@layer adoreka.tokens, adoreka.components;"));
        assert!(!sheet.to_ascii_lowercase().contains("!important"));
        assert!(!sheet.contains("@layer dx-kit"));
    }
    assert!(TOKENS_CSS.contains("--kit-canvas"));
    assert!(TOKENS_CSS.contains("--kit-ease: cubic-bezier(0.16, 1, 0.3, 1)"));
    assert!(NAVIGATION_CSS.contains("prefers-reduced-motion"));
    assert!(ENTERPRISE_CSS.contains("prefers-reduced-motion"));
}

#[test]
fn ssr_renders_theme_and_styled_components() {
    #[component]
    fn App() -> Element {
        rsx! {
            AdorekaStyles {}
            AdorekaTheme {
                theme: ThemeMode::Dark,
                density: UiDensity::Compact,
                Button {
                    variant: ButtonVariant::Primary,
                    size: ButtonSize::Sm,
                    loading: true,
                    class: "custom-btn",
                    "Save"
                }
                Button { r#type: "submit", "Submit" }
                IconButton {
                    aria_label: "Close panel",
                    variant: ButtonVariant::Ghost,
                    "×"
                }
                Badge {
                    variant: BadgeVariant::Success,
                    size: BadgeSize::Sm,
                    dot: true,
                    on_remove: |()| {},
                    "Live"
                }
                Card {
                    variant: CardVariant::Elevated,
                    CardHeader {
                        CardTitle { "Throughput" }
                        CardDescription { "Last 24 hours" }
                    }
                    CardContent { "12.4k req/s" }
                    CardFooter { "Updated just now" }
                }
                Input {
                    id: "email",
                    size: InputSize::Lg,
                    invalid: true,
                    required: true,
                    class: "custom-input",
                    placeholder: "you@example.com",
                }
                Textarea {
                    invalid: true,
                    required: true,
                    placeholder: "Notes",
                }
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    for expected in [
        r#"data-adoreka-layer="tokens""#,
        r#"data-slot="adoreka-theme""#,
        r#"data-theme="dark""#,
        r#"data-density="compact""#,
        r#"data-slot="button""#,
        r#"data-variant="primary""#,
        r#"aria-busy="true""#,
        "custom-btn",
        r#"type="button""#,
        r#"type="submit""#,
        r#"data-slot="icon-button""#,
        r#"aria-label="Close panel""#,
        r#"data-slot="badge""#,
        r#"data-slot="badge-dot""#,
        r#"data-slot="badge-remove""#,
        r#"data-slot="card""#,
        r#"data-slot="card-header""#,
        r#"data-slot="card-title""#,
        r#"data-slot="card-description""#,
        r#"data-slot="card-content""#,
        r#"data-slot="card-footer""#,
        r#"data-slot="input""#,
        r#"data-size="lg""#,
        r#"aria-invalid="true""#,
        r#"aria-required="true""#,
        "custom-input",
        r#"data-slot="textarea""#,
    ] {
        assert!(html.contains(expected), "missing expected markup: {expected}");
    }
}
