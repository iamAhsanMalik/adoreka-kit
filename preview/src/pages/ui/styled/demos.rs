//! Live interactive variant demos for all 5 styled primitives in `adoreka-components`.

use adoreka_kit::styled::{
    AdorekaTheme, Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant, Card,
    CardContent, CardDescription, CardFooter, CardHeader, CardTitle, CardVariant, IconButton,
    Input, InputSize, Textarea, UiDensity,
};
use adoreka_kit::ui::ThemeMode;
use dioxus::prelude::*;

pub fn render_button(_styled: bool) -> Element {
    rsx! { ButtonDemo {} }
}

#[component]
fn ButtonDemo() -> Element {
    let mut clicks = use_signal(|| 0_u32);
    let mut loading = use_signal(|| false);
    let count = *clicks.read();
    let is_loading = *loading.read();

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;",
                Button { variant: ButtonVariant::Primary, onclick: move |_| clicks.set(count + 1), "Primary ({count})" }
                Button { variant: ButtonVariant::Secondary, onclick: move |_| clicks.set(count + 1), "Secondary" }
                Button { variant: ButtonVariant::Outline, onclick: move |_| clicks.set(count + 1), "Outline" }
                Button { variant: ButtonVariant::Ghost, onclick: move |_| clicks.set(count + 1), "Ghost" }
                Button { variant: ButtonVariant::Danger, onclick: move |_| clicks.set(count + 1), "Danger" }
            }
            div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;",
                Button { size: ButtonSize::Xs, "Size XS" }
                Button { size: ButtonSize::Sm, "Size SM" }
                Button { size: ButtonSize::Md, "Size MD" }
                Button { size: ButtonSize::Lg, "Size LG" }
            }
            div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;",
                Button { loading: is_loading, onclick: move |_| loading.set(!is_loading), if is_loading { "Loading…" } else { "Toggle Loading" } }
                Button { disabled: true, "Disabled" }
                IconButton { aria_label: "Refresh", variant: ButtonVariant::Outline, size: ButtonSize::Sm, "↺" }
                IconButton { aria_label: "Delete", variant: ButtonVariant::Danger, size: ButtonSize::Sm, "×" }
            }
        }
    }
}

pub fn render_badge(_styled: bool) -> Element {
    rsx! { BadgeDemo {} }
}

#[component]
fn BadgeDemo() -> Element {
    let mut tags = use_signal(|| vec!["dioxus", "wasm32", "a11y"]);
    let list = tags.read().clone();

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem;",
                Badge { variant: BadgeVariant::Neutral, "Neutral" }
                Badge { variant: BadgeVariant::Accent, "Accent" }
                Badge { variant: BadgeVariant::Success, dot: true, "Success" }
                Badge { variant: BadgeVariant::Warning, dot: true, "Warning" }
                Badge { variant: BadgeVariant::Danger, dot: true, "Danger" }
                Badge { variant: BadgeVariant::Info, "Info" }
                Badge { variant: BadgeVariant::Ai, "AI" }
                Badge { variant: BadgeVariant::Outline, "Outline" }
            }
            div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;",
                Badge { size: BadgeSize::Sm, variant: BadgeVariant::Info, "Small" }
                Badge { size: BadgeSize::Md, variant: BadgeVariant::Info, "Medium" }
                for tag in list {
                    Badge {
                        key: "{tag}",
                        variant: BadgeVariant::Neutral,
                        on_remove: move |()| tags.with_mut(|v| v.retain(|t| *t != tag)),
                        "{tag}"
                    }
                }
            }
        }
    }
}

pub fn render_card(_styled: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 0.75rem;",
            for (lbl, variant) in [
                ("Default", CardVariant::Default),
                ("Elevated", CardVariant::Elevated),
                ("Subtle", CardVariant::Subtle),
                ("Outline", CardVariant::Outline),
            ] {
                Card { key: "{lbl}", variant,
                    CardHeader {
                        CardTitle { "{lbl} Card" }
                        CardDescription { "CardVariant::{lbl}" }
                    }
                    CardContent { "Composable card content slot respecting --kit-* tokens." }
                    CardFooter {
                        Badge { variant: BadgeVariant::Neutral, size: BadgeSize::Sm, "Footer slot" }
                    }
                }
            }
        }
    }
}

pub fn render_input(_styled: bool) -> Element {
    rsx! { InputDemo {} }
}

#[component]
fn InputDemo() -> Element {
    let mut val = use_signal(String::new);
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem; max-width: 24rem;",
            Input { size: InputSize::Sm, placeholder: "Small input (sm)", value: "{val.read()}", oninput: move |v: String| val.set(v) }
            Input { size: InputSize::Md, placeholder: "Medium input (md)" }
            Input { size: InputSize::Lg, placeholder: "Large input (lg)" }
            Input { invalid: true, placeholder: "Invalid state (aria-invalid=true)" }
            Input { disabled: true, placeholder: "Disabled input" }
            Textarea { placeholder: "Multi-line Textarea with resize and focus ring…" }
        }
    }
}

pub fn render_theme_styled(_styled: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
            for (lbl, theme, density) in [
                ("Light · Comfortable", ThemeMode::Light, UiDensity::Comfortable),
                ("Dark · Compact", ThemeMode::Dark, UiDensity::Compact),
            ] {
                AdorekaTheme {
                    key: "{lbl}",
                    theme,
                    density,
                    style: "padding: 1rem; border: 1px solid var(--kit-border); border-radius: 8px; display: flex; flex-direction: column; gap: 0.5rem;",
                    strong { "{lbl}" }
                    Input { size: InputSize::Md, placeholder: "Scoped density height" }
                    Button { variant: ButtonVariant::Primary, "Themed Action" }
                }
            }
        }
    }
}
