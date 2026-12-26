//! Live interactive demos for all 11 Feedback & Status primitives.

use adoreka_kit::ui::alert::{self, AlertVariant};
use adoreka_kit::ui::notifications::{NotificationItem, NotificationKind, NotificationPopover};
use adoreka_kit::ui::sound::{self, SoundEvent, SoundProfile};
use adoreka_kit::ui::theme::{self, ThemeMode};
use adoreka_kit::ui::theme_toggle::{ThemeToggle, ThemeToggleVariant};
use adoreka_kit::ui::toast::{self, ToastPosition, ToastType, ToastVariant};
use adoreka_kit::ui::{empty_state, loading_state, meter, progress, spinner};
use dioxus::prelude::*;

pub fn render_alert(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
            for (lbl, variant) in [
                ("Default", AlertVariant::Default),
                ("Info", AlertVariant::Info),
                ("Success", AlertVariant::Success),
                ("Warning", AlertVariant::Warning),
                ("Destructive", AlertVariant::Destructive),
            ] {
                alert::Root { key: "{lbl}", variant,
                    alert::Title { "{lbl} Alert" }
                    alert::Description { "AlertVariant::{lbl} semantic feedback banner." }
                }
            }
        }
    }
}

pub fn render_empty_state(_s: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
            empty_state::EmptyState {
                title: "No datasets yet".to_owned(),
                description: "Upload a CSV or JSON file to start charting.".to_owned(),
                icon: rsx! { "∅" },
                action: rsx! { button { r#type: "button", "data-slot": "button", "data-variant": "primary", "data-size": "sm", "Upload CSV" } },
            }
            empty_state::EmptyState {
                compact: true,
                title: "No matching results".to_owned(),
                description: "Compact variant for drawers and popovers.".to_owned(),
            }
        }
    }
}

pub fn render_loading_state(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            loading_state::LoadingState { label: "Syncing telemetry…".to_owned() }
            loading_state::LoadingState { compact: true, label: "Compact loading".to_owned() }
            div { style: "display: flex; align-items: center; gap: 0.75rem;",
                loading_state::Skeleton { width: "2.5rem".to_owned(), height: "2.5rem".to_owned(), rounded: true }
                div { style: "flex: 1; display: flex; flex-direction: column; gap: 0.375rem;",
                    loading_state::Skeleton { width: "60%".to_owned(), height: "0.875rem".to_owned() }
                    loading_state::Skeleton { width: "90%".to_owned(), height: "0.75rem".to_owned() }
                }
            }
        }
    }
}

pub fn render_meter(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem; max-width: 24rem;",
            for (lbl, val) in [("Storage Used", 38.0), ("API Quota", 82.0)] {
                meter::Root { key: "{lbl}", value: val, min: 0.0, max: 100.0,
                    div { style: "display: flex; justify-content: space-between; font-size: 0.75rem;",
                        meter::Label { "{lbl}" }
                        meter::Value {}
                    }
                    meter::Track { meter::Indicator {} }
                }
            }
        }
    }
}

pub fn render_notifications(_s: bool) -> Element {
    rsx! { NotificationsDemo {} }
}

#[component]
fn NotificationsDemo() -> Element {
    let mut items = use_signal(|| {
        vec![
            NotificationItem::new("1", "Deploy succeeded", "2m ago")
                .kind(NotificationKind::Success),
            NotificationItem::new("2", "Quota at 85%", "14m ago").kind(NotificationKind::Warning),
            NotificationItem::new("3", "Webhook failed", "1h ago")
                .kind(NotificationKind::Error)
                .unread(false),
        ]
    });
    rsx! {
        NotificationPopover {
            items: items.read().clone(),
            default_open: true,
            footer_label: "View all notifications".to_owned(),
            on_mark_all_read: move |()| {
                items.with_mut(|list| {
                    for i in list {
                        i.unread = false;
                    }
                });
            },
        }
    }
}

pub fn render_progress(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem; max-width: 24rem;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;", "Determinate (64%)" }
                progress::Root { aria_label: "Determinate progress", value: Some(64.0), max: 100.0, progress::Indicator {} }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;", "Complete (100%)" }
                progress::Root { aria_label: "Complete progress", value: Some(100.0), max: 100.0, progress::Indicator {} }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;", "Indeterminate" }
                progress::Root { aria_label: "Indeterminate progress", value: None, max: 100.0, progress::Indicator {} }
            }
        }
    }
}

pub fn render_sound(_s: bool) -> Element {
    rsx! {
        sound::Provider { default_enabled: true, default_profile: SoundProfile::Subtle,
            SoundControls {}
        }
    }
}

#[component]
fn SoundControls() -> Element {
    let mut ctx = sound::use_sound();
    let enabled = *ctx.enabled.read();
    let last = ctx.last_event.read().map_or("None", |e| e.as_str());
    rsx! {
        sound::Region { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;",
            sound::Toggle { aria_label: if enabled { "Sound: On" } else { "Sound: Muted" }, if enabled { "Sound: On" } else { "Sound: Muted" } }
            button { r#type: "button", "data-slot": "button", "data-variant": "outline", "data-size": "sm", onclick: move |_| ctx.play(SoundEvent::Click), "Click" }
            button { r#type: "button", "data-slot": "button", "data-variant": "outline", "data-size": "sm", onclick: move |_| ctx.play(SoundEvent::Success), "Success" }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Last cue: {last}" }
        }
    }
}

pub fn render_spinner(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; align-items: center; gap: 1rem;",
            spinner::Root { label: "Loading workspace" }
            span { style: "font-size: 0.8125rem; color: var(--kit-fg-secondary);", "Honors prefers-reduced-motion: reduce" }
        }
    }
}

pub fn render_theme(_s: bool) -> Element {
    rsx! {
        theme::Provider { default_mode: ThemeMode::Light,
            style: "padding: 0.875rem; border: 1px solid var(--kit-border); border-radius: 8px; display: flex; align-items: center; gap: 0.75rem;",
            theme::Toggle { cycle: true, aria_label: "Cycle Theme (Light → Dark → System)", "Cycle Theme (Light → Dark → System)" }
            ThemeReadout {}
        }
    }
}

#[component]
fn ThemeReadout() -> Element {
    let ctx = theme::use_theme();
    let mode = ctx.mode.read().as_str();
    rsx! { span { style: "font-size: 0.75rem; font-family: var(--kit-font-mono);", "data-theme=\"{mode}\"" } }
}

pub fn render_theme_toggle(_s: bool) -> Element {
    rsx! { ThemeToggleDemo {} }
}

#[component]
fn ThemeToggleDemo() -> Element {
    let mut mode = use_signal(|| ThemeMode::Light);
    let cur = *mode.read();
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 1rem;",
            ThemeToggle { mode: Some(cur), toggle_variant: ThemeToggleVariant::Icon, show_label: true, on_change: move |m| mode.set(m) }
            ThemeToggle { mode: Some(cur), toggle_variant: ThemeToggleVariant::Pill, show_label: true, on_change: move |m| mode.set(m) }
            ThemeToggle { mode: Some(cur), toggle_variant: ThemeToggleVariant::Segmented, on_change: move |m| mode.set(m) }
        }
    }
}

pub fn render_toast(_s: bool) -> Element {
    rsx! {
        toast::Provider { position: ToastPosition::BottomRight,
            toast::List { style: "display: flex; flex-direction: column; gap: 0.5rem; position: static;",
                for (lbl, kind, variant) in [
                    ("Info · Default", ToastType::Info, ToastVariant::Default),
                    ("Success · Subtle", ToastType::Success, ToastVariant::Subtle),
                    ("Warning · Solid", ToastType::Warning, ToastVariant::Solid),
                    ("Error · Alert", ToastType::Error, ToastVariant::Default),
                ] {
                    toast::Root { key: "{lbl}", toast_type: kind, variant,
                        div {
                            toast::Title { "{lbl}" }
                            toast::Description { "ToastType::{kind:?} · ToastVariant::{variant:?}" }
                        }
                        toast::Action { "Undo" }
                        toast::Close { "×" }
                    }
                }
            }
        }
    }
}
