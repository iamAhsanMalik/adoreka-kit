//! Live interactive demos for all 11 Overlays & Dialogs primitives.

use adoreka_kit::ui::confirm_dialog::ConfirmTone;
use adoreka_kit::ui::drawer::DrawerSide;
use adoreka_kit::ui::media_lightbox::LightboxItem;
use adoreka_kit::ui::{
    ContentAlign, ContentSide, alert_dialog, command_palette, confirm_dialog, context_menu, dialog,
    drawer, hover_card, media_lightbox, popover, portal, tooltip,
};
use dioxus::prelude::*;

pub fn render_alert_dialog(_s: bool) -> Element {
    rsx! {
        alert_dialog::Root { open: None,
            alert_dialog::Trigger { "Revoke API Key" }
            alert_dialog::Backdrop {}
            alert_dialog::Popup {
                alert_dialog::Title { "Revoke production key?" }
                alert_dialog::Description { "Connected services will stop authenticating immediately." }
                alert_dialog::Actions {
                    alert_dialog::Close { "Cancel" }
                    alert_dialog::Action { "Revoke Key" }
                }
            }
        }
    }
}

pub fn render_command_palette(_s: bool) -> Element {
    rsx! { CommandPaletteDemo {} }
}

#[component]
fn CommandPaletteDemo() -> Element {
    let mut open = use_signal(|| false);
    let mut last = use_signal(|| "None".to_owned());
    let items = vec![
        command_palette::CommandItem::new("new", "New Dashboard", "Workspace").shortcut("⌘N"),
        command_palette::CommandItem::new("theme", "Toggle Theme", "Preferences").shortcut("⌘T"),
        command_palette::CommandItem::new("export", "Export CSV", "Data").subtitle("Download view"),
    ];
    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.75rem;",
            button {
                r#type: "button",
                "data-slot": "button",
                "data-variant": "outline",
                "data-size": "sm",
                onclick: move |_| open.set(true),
                "Open Command Palette (⌘K)"
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Last: {last.read()}" }
        }
        command_palette::CommandPaletteFrame {
            open: *open.read(),
            items,
            on_close: move |()| open.set(false),
            on_select: move |id: String| {
                last.set(id);
                open.set(false);
            },
        }
    }
}

pub fn render_confirm_dialog(_s: bool) -> Element {
    rsx! { ConfirmDialogDemo {} }
}

#[component]
fn ConfirmDialogDemo() -> Element {
    let mut active = use_signal(|| None::<ConfirmTone>);
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem;",
            for (label, variant, tone) in [
                ("Neutral", "outline", ConfirmTone::Neutral),
                ("Warning", "secondary", ConfirmTone::Warning),
                ("Danger", "danger", ConfirmTone::Danger),
            ] {
                button {
                    key: "{label}",
                    r#type: "button",
                    "data-slot": "button",
                    "data-variant": "{variant}",
                    "data-size": "sm",
                    onclick: move |_| active.set(Some(tone)),
                    "Open {label}"
                }
            }
        }
        if let Some(tone) = *active.read() {
            confirm_dialog::ConfirmDialog {
                open: true,
                tone,
                title: match tone {
                    ConfirmTone::Neutral => "Confirm action",
                    ConfirmTone::Warning => "Warning confirmation",
                    ConfirmTone::Danger => "Danger confirmation",
                }
                .to_owned(),
                description: "ConfirmDialog emits data-tone for styling destructive vs caution flows.".to_owned(),
                confirm_label: "Confirm".to_owned(),
                cancel_label: "Cancel".to_owned(),
                on_confirm: move |()| active.set(None),
                on_cancel: move |()| active.set(None),
            }
        }
    }
}

pub fn render_context_menu(_s: bool) -> Element {
    rsx! { ContextMenuDemo {} }
}

#[component]
fn ContextMenuDemo() -> Element {
    let mut last_action = use_signal(|| "None".to_owned());
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
            context_menu::Root { open: None,
                context_menu::Trigger {
                    style: "padding: 1.5rem; border: 1px dashed var(--kit-border-strong); border-radius: 8px; text-align: center;",
                    "Right-click this area to open Context Menu"
                }
                context_menu::Popup {
                    context_menu::Item { index: 0, on_select: move |()| last_action.set("Copy link".to_owned()), "Copy link" }
                    context_menu::Item { index: 1, on_select: move |()| last_action.set("Duplicate".to_owned()), "Duplicate" }
                    context_menu::Item { index: 2, disabled: true, "Archive (Disabled)" }
                }
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Last action: {last_action.read()}" }
        }
    }
}

pub fn render_dialog(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center;",
            dialog::Root { open: None, is_modal: true,
                dialog::Trigger { "Invite Team Member" }
                dialog::Backdrop {}
                dialog::Popup {
                    dialog::Title { "Invite Team Member" }
                    dialog::Description { "Send a workspace invite with Editor permissions. Traps focus and dismisses on Escape." }
                    div { style: "display: flex; flex-direction: column; gap: 0.5rem; margin: 0.75rem 0;",
                        label { style: "font-size: 0.75rem; font-weight: 600; color: var(--kit-fg-secondary);", "Email address" }
                        input {
                            r#type: "email",
                            aria_label: "Collaborator email",
                            placeholder: "alex@company.com",
                            style: "min-height: 2.25rem; padding: 0.375rem 0.625rem; border: 1px solid var(--kit-border-strong); border-radius: 6px; background: var(--kit-surface); color: var(--kit-fg);",
                        }
                    }
                    div { style: "display: flex; justify-content: flex-end; gap: 0.5rem;",
                        dialog::Close { "Cancel" }
                        dialog::Close { "Send Invite" }
                    }
                }
            }
            dialog::Root { open: None, is_modal: false,
                dialog::Trigger { "Open Token Inspector" }
                dialog::Popup {
                    dialog::Title { "Token Inspector" }
                    dialog::Description { "Non-modal dialog (aria-modal=\"false\") letting you interact with the page while open." }
                    div { style: "display: flex; flex-direction: column; gap: 0.25rem; margin: 0.5rem 0; font-family: var(--kit-font-mono); font-size: 0.75rem; color: var(--kit-fg-secondary);",
                        span { "--kit-radius: 6px" }
                        span { "--kit-h-control: 42px" }
                    }
                    dialog::Close { "Close" }
                }
            }
        }
    }
}

pub fn render_drawer(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem;",
            for (label, side, summary) in [
                ("Left", DrawerSide::Left, "Navigation links and workspace switcher."),
                ("Right", DrawerSide::Right, "Filter active records by status, owner, and date range."),
                ("Top", DrawerSide::Top, "Quick announcements and deployment status banner."),
                ("Bottom", DrawerSide::Bottom, "Mobile-friendly action sheet with drag handle."),
            ] {
                drawer::Root { key: "{label}", open: None, side,
                    drawer::Trigger { "Open {label}" }
                    drawer::Backdrop {}
                    drawer::Popup {
                        drawer::Handle {}
                        drawer::Title { "{label} Sheet" }
                        drawer::Description { "{summary}" }
                        div { style: "display: flex; justify-content: flex-end; gap: 0.5rem; margin-top: 0.75rem;",
                            drawer::Close { "Done" }
                        }
                    }
                }
            }
        }
    }
}

pub fn render_hover_card(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1rem;",
            hover_card::Root { open: None,
                hover_card::Trigger { "@adoreka-kit (Hover/Focus)" }
                hover_card::Popup { side: ContentSide::Bottom, align: ContentAlign::Start,
                    strong { "Adoreka Kit" }
                    p { style: "margin: 0.25rem 0 0; font-size: 0.75rem;", "Headless-first Dioxus 0.8 UI, Charts & Grid." }
                }
            }
        }
    }
}

pub fn render_media_lightbox(_s: bool) -> Element {
    rsx! { MediaLightboxDemo {} }
}

#[component]
fn MediaLightboxDemo() -> Element {
    let mut open = use_signal(|| false);
    let mut index = use_signal(|| 0_usize);
    let items = vec![
        LightboxItem::code("demo.rs")
            .title("Rust Snippet")
            .code_preview("fn main() { println!(\"hello adoreka\"); }"),
        LightboxItem::archive("bundle.zip").title("Archive Contents").archive_entries(vec![
            ("src/lib.rs".to_owned(), "2.1 KB".to_owned(), false),
            ("assets/".to_owned(), "—".to_owned(), true),
        ]),
    ];
    rsx! {
        button {
            r#type: "button",
            "data-slot": "button",
            "data-variant": "outline",
            "data-size": "sm",
            onclick: move |_| open.set(true),
            "Open Media Lightbox (2 items)"
        }
        media_lightbox::MediaLightbox {
            open: *open.read(),
            items,
            active_index: *index.read(),
            on_close: move |()| open.set(false),
            on_change_index: move |next: usize| index.set(next),
        }
    }
}

pub fn render_popover(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem;",
            for (label, side, align) in [
                ("Bottom Start", ContentSide::Bottom, ContentAlign::Start),
                ("Top Center", ContentSide::Top, ContentAlign::Center),
            ] {
                popover::Root { key: "{label}", open: None,
                    popover::Trigger { "{label}" }
                    popover::Popup { side, align,
                        popover::Title { "{label} Popover" }
                        popover::Description { "Dismiss via Escape or outside click." }
                        popover::Close { "Close" }
                    }
                }
            }
        }
    }
}

pub fn render_portal(_s: bool) -> Element {
    rsx! { PortalDemo {} }
}

#[component]
fn PortalDemo() -> Element {
    let slot = portal::use_portal();
    let mut moved = use_signal(|| true);
    let is_moved = *moved.read();
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            button {
                r#type: "button",
                "data-slot": "button",
                "data-variant": "outline",
                "data-size": "sm",
                onclick: move |_| moved.set(!is_moved),
                if is_moved { "Recall from PortalOut" } else { "Send to PortalOut" }
            }
            if is_moved {
                portal::PortalIn { portal: slot,
                    div { style: "padding: 0.5rem 0.75rem; border: 1px solid var(--kit-accent); border-radius: 6px;", "Rendered inside PortalOut destination!" }
                }
            }
            div { style: "padding: 0.75rem; border: 1px dashed var(--kit-border-strong); border-radius: 6px;",
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-muted); margin-bottom: 0.25rem;", "PortalOut Host" }
                portal::PortalOut { portal: slot }
            }
        }
    }
}

pub fn render_tooltip(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1rem;",
            for (label, side) in [
                ("Top", ContentSide::Top),
                ("Bottom", ContentSide::Bottom),
                ("Left", ContentSide::Left),
                ("Right", ContentSide::Right),
            ] {
                tooltip::Root { key: "{label}", open: None,
                    tooltip::Trigger { "Hover/Focus ({label})" }
                    tooltip::Popup { side, align: ContentAlign::Center, "Tooltip on {label} side" }
                }
            }
        }
    }
}
