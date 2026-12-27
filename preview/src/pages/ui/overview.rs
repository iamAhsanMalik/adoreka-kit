//! UI Pillar Page 1: Core controls with live `[Headless | Styled]` toggle.

use adoreka_kit::styled::{
    AdorekaStyles, AdorekaTheme, Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant,
    Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, IconButton, UiDensity,
};
use adoreka_kit::ui::{
    ThemeMode, copy_button, empty_state, loading_state, split_button, theme_toggle,
};
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::ui_data::snippets::{UI_CORE_HEADLESS_SNIPPET, UI_CORE_STYLED_SNIPPET};

/// Interactive core controls demo page toggling opt-in layered styling cleanly.
#[component]
pub fn UiOverviewPage() -> Element {
    let mut styled = use_signal(|| true);
    let mut compact = use_signal(|| false);
    let mut dark_preview = use_signal(|| dx_docs_kit::browser::load_theme() == ColorTheme::Dark);
    let clicks = use_signal(|| 0u32);
    let last_action = use_signal(|| "Ready".to_owned());

    let is_styled = *styled.read();
    let is_compact = *compact.read();
    let is_dark = *dark_preview.read();
    let theme = if is_dark { ThemeMode::Dark } else { ThemeMode::Light };
    let density = if is_compact { UiDensity::Compact } else { UiDensity::Comfortable };

    rsx! {
        section { id: "ui-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "UI Pillar · 110 Documented Components",
                title: "Headless & Styled UI Components",
                description: "105 zero-CSS WAI-ARIA primitives plus 5 opt-in styled wrappers using layered design tokens (@layer adoreka.tokens, adoreka.components;) and zero document::eval.",
            }
        }

        section { id: "ui-core-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Core Controls & Layered Theme Tokens",
                code: UI_CORE_STYLED_SNIPPET,
                headless_code: Some(UI_CORE_HEADLESS_SNIPPET),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Density"),
                        DemoControlButton { active: !is_compact, on_click: move |()| compact.set(false), label: "Comfortable" }
                        DemoControlButton { active: is_compact, on_click: move |()| compact.set(true), label: "Compact" }
                    }
                    DemoControlGroup {
                        label: Some("Preview"),
                        DemoControlButton { active: !is_dark, on_click: move |()| dark_preview.set(false), label: "Light" }
                        DemoControlButton { active: is_dark, on_click: move |()| dark_preview.set(true), label: "Dark" }
                    }
                }),
                if is_styled {
                    AdorekaStyles {}
                    AdorekaTheme {
                        theme,
                        density,
                        style: "width: 100%; box-sizing: border-box; padding: 1.25rem; border-radius: 8px; display: flex; flex-direction: column; gap: 1rem;",
                        {render_core_samples(clicks, last_action)}
                    }
                } else {
                    div {
                        style: "width: 100%; box-sizing: border-box; display: flex; flex-direction: column; gap: 1rem;",
                        {render_core_samples(clicks, last_action)}
                    }
                }
            }
        }

        section { id: "ui-core-notes", class: "dx-doc-section",
            Callout {
                kind: CalloutKind::Tip,
                title: "Headless-First Feature Contract",
                "Apps using `adoreka-kit --no-default-features --features ui` compile with zero CSS, zero theme assets, and typed wasm32 web_sys DOM guards (no document::eval). Enable `ui-styled` only when you want the opt-in @layer adoreka.* theme."
            }
        }
    }
}

fn render_core_samples(mut clicks: Signal<u32>, mut last_action: Signal<String>) -> Element {
    let count = *clicks.read();
    let status = last_action.read().clone();

    rsx! {
        Card {
            CardHeader {
                CardTitle { "Action Controls" }
                CardDescription { "Clicks: {count} · Last action: {status}" }
            }
            CardContent {
                div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;",
                    Button {
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            clicks.set(count + 1);
                            last_action.set("Primary clicked".to_owned());
                        },
                        "Primary"
                    }
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| last_action.set("Secondary clicked".to_owned()),
                        "Secondary"
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| last_action.set("Outline clicked".to_owned()),
                        "Outline"
                    }
                    Button {
                        variant: ButtonVariant::Danger,
                        size: ButtonSize::Sm,
                        onclick: move |_| last_action.set("Danger clicked".to_owned()),
                        "Danger"
                    }
                    IconButton {
                        aria_label: "Reset counter",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            clicks.set(0);
                            last_action.set("Reset".to_owned());
                        },
                        "↺"
                    }
                }
            }
            CardFooter {
                Badge { variant: BadgeVariant::Success, size: BadgeSize::Sm, dot: true, "WCAG 2.2 AA" }
                Badge { variant: BadgeVariant::Info, size: BadgeSize::Sm, "105 Primitives" }
                Badge { variant: BadgeVariant::Ai, size: BadgeSize::Sm, "Zero eval" }
                Badge { variant: BadgeVariant::Warning, size: BadgeSize::Sm, "Blitz safe" }
            }
        }
        div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center;",
            copy_button::CopyButton {
                text: "cargo add adoreka-kit --features ui-styled",
                label: "Copy install cmd",
                on_copied: move |_| last_action.set("Copied command".to_owned()),
            }
            split_button::SplitButton {
                label: "Publish",
                items: vec![
                    split_button::SplitButtonItem::new("draft", "Save draft"),
                    split_button::SplitButtonItem::new("preview", "Preview"),
                ],
                on_click: move |()| last_action.set("Published".to_owned()),
                on_select: move |id| last_action.set(format!("Selected: {id}")),
            }
            theme_toggle::ThemeToggle {
                default_mode: ThemeMode::Light,
                toggle_variant: theme_toggle::ThemeToggleVariant::Segmented,
            }
        }
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
            div {
                loading_state::LoadingState { label: "Synchronizing tokens..." }
                loading_state::Skeleton { width: "100%", height: "0.75rem", rounded: true }
            }
            empty_state::EmptyState {
                compact: true,
                title: "No pending issues",
                description: "All checks are passing across platforms.",
            }
        }
    }
}
