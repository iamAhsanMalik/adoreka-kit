//! UI Pillar Page 3: Enterprise widgets & app-shell overlays.

use adoreka_kit::styled::{AdorekaStyles, AdorekaTheme, Button, ButtonVariant, UiDensity};
use adoreka_kit::ui::{
    ThemeMode, code_block, command_palette, confirm_dialog, notifications, page_header, pricing,
    stat_card, switcher, timeline, user_menu,
};
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::ui_data::snippets::{UI_ENTERPRISE_HEADLESS_SNIPPET, UI_ENTERPRISE_STYLED_SNIPPET};

/// Interactive enterprise composites and shell overlays demo page.
#[component]
pub fn UiEnterprisePage() -> Element {
    let mut styled = use_signal(|| true);
    let period = use_signal(|| pricing::BillingPeriod::Monthly);
    let active_scope = use_signal(|| "acme".to_owned());
    let confirm_open = use_signal(|| false);
    let palette_open = use_signal(|| false);
    let last_event = use_signal(|| "None yet".to_owned());

    let is_styled = *styled.read();
    let content =
        render_enterprise_demos(period, active_scope, confirm_open, palette_open, last_event);

    rsx! {
        section { id: "ui-enterprise-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "UI Pillar · Enterprise & Shell",
                title: "Enterprise Composites & App Shell",
                description: "KPI stat cards with sparklines, timelines, pricing cards, code blocks, scope/user menus, notifications, confirm dialogs, and keyboard command palettes.",
            }
        }

        section { id: "ui-enterprise-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Enterprise & Shell Components",
                code: UI_ENTERPRISE_STYLED_SNIPPET,
                headless_code: Some(UI_ENTERPRISE_HEADLESS_SNIPPET),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                if is_styled {
                    AdorekaStyles {}
                    AdorekaTheme {
                        theme: ThemeMode::Light,
                        density: UiDensity::Comfortable,
                        style: "width: 100%; padding: 1.25rem; border-radius: 8px; display: flex; flex-direction: column; gap: 1rem;",
                        {content}
                    }
                } else {
                    div {
                        style: "width: 100%; display: flex; flex-direction: column; gap: 1rem;",
                        {content}
                    }
                }
            }
        }
    }
}

fn render_enterprise_demos(
    mut period: Signal<pricing::BillingPeriod>,
    mut active_scope: Signal<String>,
    mut confirm_open: Signal<bool>,
    mut palette_open: Signal<bool>,
    mut last_event: Signal<String>,
) -> Element {
    let cur_period = *period.read();
    let event_text = last_event.read().clone();

    rsx! {
        page_header::PageHeader {
            variant: page_header::PageHeaderVariant::Compact,
            title: "Workspace Console",
            badge: "Live",
            bordered: true,
            description: "Last overlay event: {event_text}",
            breadcrumbs: vec![
                page_header::HeaderBreadcrumb::new("home", "Home"),
                page_header::HeaderBreadcrumb::new("ui", "UI"),
            ],
            actions: Some(rsx! {
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| palette_open.set(true),
                    "Command Palette"
                }
                Button {
                    variant: ButtonVariant::Danger,
                    onclick: move |_| confirm_open.set(true),
                    "Archive"
                }
            }),
        }
        div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center;",
            switcher::ScopeSwitcher {
                active_id: active_scope.read().clone(),
                options: vec![
                    switcher::ScopeOption::new("acme", "Acme Corp").domain("acme.example"),
                    switcher::ScopeOption::new("labs", "Adoreka Labs").domain("labs.example"),
                ],
                on_select: move |id: String| {
                    active_scope.set(id.clone());
                    last_event.set(format!("Scope -> {id}"));
                },
            }
            notifications::NotificationPopover {
                items: vec![
                    notifications::NotificationItem::new("n1", "CI passed", "2m")
                        .kind(notifications::NotificationKind::Success),
                    notifications::NotificationItem::new("n2", "Review requested", "1h")
                        .unread(false),
                ],
                on_select: move |id| last_event.set(format!("Notification {id}")),
            }
            user_menu::UserMenu {
                profile: user_menu::UserProfileInfo::new("Ada Lovelace", "ada@example.com")
                    .role("Maintainer"),
                items: vec![user_menu::UserMenuItem::new("prefs", "Preferences")],
                on_action: move |id| last_event.set(format!("Menu -> {id}")),
            }
        }
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
            stat_card::StatCard {
                label: "P99 Latency",
                value: "14ms",
                delta: "-3ms",
                trend: stat_card::StatTrend::Up,
                sparkline: vec![22.0, 19.0, 17.0, 15.0, 14.0],
            }
            timeline::Timeline {
                items: vec![
                    timeline::TimelineItem::new("t1", "Release v0.1", "Now")
                        .tone(timeline::TimelineTone::Success),
                    timeline::TimelineItem::new("t2", "Audit green", "5m ago")
                        .tone(timeline::TimelineTone::Info),
                ],
            }
        }
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            pricing::BillingToggle {
                period: cur_period,
                on_change: move |next| period.set(next),
            }
            pricing::PricingCard {
                period: cur_period,
                tier: pricing::PricingTier::new("pro", "Team Pro", "$29", "$24")
                    .unit("/seat")
                    .highlighted(true)
                    .features(vec!["105 UI primitives".to_owned(), "Zero eval".to_owned()]),
                on_select: move |id| last_event.set(format!("Selected tier: {id}")),
            }
        }
        code_block::CodeBlock {
            title: "example.rs",
            language: "rust",
            show_line_numbers: true,
            code: "let status = \"ok\";",
        }
        confirm_dialog::ConfirmDialog {
            open: *confirm_open.read(),
            title: "Archive workspace?",
            description: "You can restore archived items within 30 days.",
            tone: confirm_dialog::ConfirmTone::Danger,
            confirm_label: "Archive",
            on_confirm: move |()| {
                confirm_open.set(false);
                last_event.set("Confirmed archive".to_owned());
            },
            on_cancel: move |()| {
                confirm_open.set(false);
                last_event.set("Cancelled archive".to_owned());
            },
        }
        command_palette::CommandPaletteFrame {
            open: *palette_open.read(),
            items: vec![
                command_palette::CommandItem::new("docs", "Open Docs", "Navigation").shortcut("G D"),
                command_palette::CommandItem::new("theme", "Toggle Theme", "Preferences"),
            ],
            on_close: move |()| palette_open.set(false),
            on_select: move |id| {
                palette_open.set(false);
                last_event.set(format!("Command -> {id}"));
            },
        }
    }
}
