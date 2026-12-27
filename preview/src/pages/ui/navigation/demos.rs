//! Live interactive demos for all 12 Navigation & Menus primitives.

use adoreka_kit::ui::stepper::StepperOrientation;
use adoreka_kit::ui::{
    breadcrumb, dropdown_menu, language_switcher, menubar, mobile_bottom_nav, navbar, stepper,
    switcher, table_pagination, tabs, toolbar, user_menu,
};
use dioxus::prelude::*;

pub fn render_breadcrumb(_s: bool) -> Element {
    rsx! {
        breadcrumb::Root {
            breadcrumb::List {
                breadcrumb::Item { breadcrumb::Link { href: "#/docs", "Docs" } }
                breadcrumb::Separator { "/" }
                breadcrumb::Item { breadcrumb::Ellipsis {} }
                breadcrumb::Separator { "/" }
                breadcrumb::Item { breadcrumb::Link { href: "#/ui", "UI" } }
                breadcrumb::Separator { "/" }
                breadcrumb::Item { breadcrumb::Page { "Breadcrumb" } }
            }
        }
    }
}

pub fn render_dropdown_menu(_s: bool) -> Element {
    rsx! { DropdownMenuDemo {} }
}

#[component]
fn DropdownMenuDemo() -> Element {
    let mut last_action = use_signal(|| "None".to_owned());
    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.75rem; flex-wrap: wrap;",
            dropdown_menu::Root { open: None,
                dropdown_menu::Trigger { "Actions ▾" }
                dropdown_menu::Popup {
                    dropdown_menu::Item { index: 0, value: "edit", on_select: move |v: &str| last_action.set(v.to_owned()), "Edit" }
                    dropdown_menu::Item { index: 1, value: "dup", on_select: move |v: &str| last_action.set(v.to_owned()), "Duplicate" }
                    dropdown_menu::Item { index: 2, value: "del", disabled: true, "Delete (Disabled)" }
                }
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Last action: {last_action.read()}" }
        }
    }
}

pub fn render_language_switcher(_s: bool) -> Element {
    rsx! { LanguageSwitcherDemo {} }
}

#[component]
fn LanguageSwitcherDemo() -> Element {
    let mut lang = use_signal(|| "en".to_owned());
    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.75rem;",
            language_switcher::LanguageSwitcher {
                value: lang.read().clone(),
                on_change: move |opt: language_switcher::LanguageOption| lang.set(opt.code),
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Active locale: {lang.read()}" }
        }
    }
}

pub fn render_menubar(_s: bool) -> Element {
    rsx! {
        menubar::Root {
            menubar::Menu { index: 0,
                menubar::Trigger { "File" }
                menubar::Popup {
                    menubar::Item { "New Tab" }
                    menubar::Item { "Export" }
                }
            }
            menubar::Menu { index: 1,
                menubar::Trigger { "Edit" }
                menubar::Popup {
                    menubar::Item { "Undo" }
                    menubar::Item { "Redo" }
                }
            }
            menubar::Menu { index: 2,
                menubar::Trigger { "View" }
                menubar::Popup {
                    menubar::Item { "Zoom In" }
                    menubar::Item { disabled: true, "Fullscreen (Disabled)" }
                }
            }
        }
    }
}

pub fn render_mobile_bottom_nav(_s: bool) -> Element {
    rsx! { MobileNavDemo {} }
}

#[component]
fn MobileNavDemo() -> Element {
    let mut active = use_signal(|| "home".to_owned());
    let cur = active.read().clone();
    rsx! {
        mobile_bottom_nav::MobileBottomNav {
            items: vec![
                mobile_bottom_nav::MobileNavItem::new("home", "Home", rsx! { "⌂" }).active(cur == "home"),
                mobile_bottom_nav::MobileNavItem::new("charts", "Charts", rsx! { "∿" }).active(cur == "charts"),
                mobile_bottom_nav::MobileNavItem::without_icon("new", "New").accent(true).active(cur == "new"),
                mobile_bottom_nav::MobileNavItem::new("settings", "Settings", rsx! { "⚙" }).active(cur == "settings"),
            ],
            on_select: move |id: String| active.set(id),
        }
    }
}

pub fn render_navbar(_s: bool) -> Element {
    rsx! {
        navbar::Root { aria_label: "Demo navigation",
            navbar::Nav { index: 0,
                navbar::Trigger { "Products ▾" }
                navbar::Popup {
                    navbar::Item { href: "#/charts", "Charts" }
                    navbar::Item { href: "#/data-grid", "Data Grid" }
                }
            }
            navbar::Item { href: "#/ui", current: true, "UI" }
            navbar::Item { "Pricing" }
        }
    }
}

pub fn render_stepper(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.5rem;",
            stepper::Root { active_step: None, default_step: 1, orientation: StepperOrientation::Horizontal,
                for (step, title, desc) in [(0, "Account", "Email verified"), (1, "Workspace", "Pick region"), (2, "Launch", "Go live")] {
                    stepper::Item { key: "h-{step}", step,
                        stepper::Trigger {
                            stepper::Indicator { "{step + 1}" }
                            stepper::Title { "{title}" }
                            stepper::Description { "{desc}" }
                        }
                    }
                    if step < 2 { stepper::Separator { key: "hs-{step}" } }
                }
            }
            stepper::Root { active_step: None, default_step: 2, orientation: StepperOrientation::Vertical,
                for (step, title) in [(0, "Schema"), (1, "Transform"), (2, "Deploy")] {
                    stepper::Item { key: "v-{step}", step,
                        stepper::Trigger {
                            stepper::Indicator { "{step + 1}" }
                            stepper::Title { "{title}" }
                        }
                    }
                }
            }
        }
    }
}

pub fn render_switcher(_s: bool) -> Element {
    rsx! { SwitcherDemo {} }
}

#[component]
fn SwitcherDemo() -> Element {
    let mut active = use_signal(|| "acme".to_owned());
    rsx! {
        switcher::ScopeSwitcher {
            active_id: active.read().clone(),
            options: vec![
                switcher::ScopeOption::new("acme", "Acme Corp").domain("acme.app").meta("Pro · 14"),
                switcher::ScopeOption::new("beta", "Beta Labs").domain("beta.io").meta("Free · 3"),
            ],
            create_label: "New workspace".to_owned(),
            manage_label: "Manage".to_owned(),
            on_select: move |id: String| active.set(id),
        }
    }
}

pub fn render_pagination(_s: bool) -> Element {
    rsx! { NumberedPaginationDemo {} }
}

#[component]
fn NumberedPaginationDemo() -> Element {
    use adoreka_kit::ui::pagination::{self, PaginationToken};
    let mut page = use_signal(|| 5_usize);
    let current = *page.read();
    let total = 12_usize;
    let tokens = pagination::pagination_pages(current, total, 1);

    rsx! {
        pagination::Root {
            pagination::Content {
                pagination::Item {
                    pagination::Previous {
                        disabled: current <= 1,
                        on_select: move |()| page.set(current.saturating_sub(1).max(1)),
                    }
                }
                for (idx, tok) in tokens.into_iter().enumerate() {
                    pagination::Item { key: "{idx}",
                        match tok {
                            PaginationToken::Page(p) => rsx! {
                                pagination::Link {
                                    active: p == current,
                                    on_select: move |()| page.set(p),
                                    "{p}"
                                }
                            },
                            PaginationToken::Ellipsis => rsx! {
                                pagination::Ellipsis {}
                            },
                        }
                    }
                }
                pagination::Item {
                    pagination::Next {
                        disabled: current >= total,
                        on_select: move |()| page.set((current + 1).min(total)),
                    }
                }
            }
        }
    }
}

pub fn render_table_pagination(_s: bool) -> Element {
    rsx! { PaginationDemo {} }
}

#[component]
fn PaginationDemo() -> Element {
    let mut page = use_signal(|| 2_usize);
    let mut size = use_signal(|| 15_usize);
    rsx! {
        table_pagination::TablePaginationBar {
            page: *page.read(),
            page_size: *size.read(),
            total_items: 142,
            item_label: "components".to_owned(),
            on_page_change: move |p: usize| page.set(p),
            on_page_size_change: move |s: usize| {
                size.set(s);
                page.set(1);
            },
        }
    }
}

pub fn render_tabs(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.5rem;",
            tabs::Root { value: None, default_value: "overview".to_owned(), horizontal: true,
                tabs::List {
                    tabs::Tab { index: 0, value: "overview", "Overview" }
                    tabs::Tab { index: 1, value: "tokens", "Tokens" }
                    tabs::Tab { index: 2, value: "disabled", disabled: true, "Disabled" }
                }
                tabs::Panel { index: 0, value: "overview",
                    "Manage workspace members, API keys, and billing preferences from one unified surface. Press Left/Right arrow keys to cycle tabs."
                }
                tabs::Panel { index: 1, value: "tokens",
                    "Design tokens live inside @layer adoreka.tokens with automatic Light and Dark polarity across --kit-canvas, --kit-surface, and --kit-accent."
                }
            }
            tabs::Root { value: None, default_value: "a".to_owned(), horizontal: false,
                tabs::List {
                    tabs::Tab { index: 0, value: "a", "General" }
                    tabs::Tab { index: 1, value: "b", "Security" }
                }
                tabs::Panel { index: 0, value: "a",
                    "Configure default locale, density preset (Comfortable / Compact), and notification preferences."
                }
                tabs::Panel { index: 1, value: "b",
                    "Enforce SSO, rotate signing secrets every 30 days, and audit active sessions."
                }
            }
        }
    }
}

pub fn render_toolbar(_s: bool) -> Element {
    rsx! {
        toolbar::Root { aria_label: "Formatting toolbar",
            toolbar::Button { index: 0, "Undo" }
            toolbar::Button { index: 1, "Redo" }
            toolbar::Separator {}
            toolbar::Button { index: 2, "Bold" }
            toolbar::Button { index: 3, disabled: true, "Disabled" }
        }
    }
}

pub fn render_user_menu(_s: bool) -> Element {
    rsx! { UserMenuDemo {} }
}

#[component]
fn UserMenuDemo() -> Element {
    let mut last = use_signal(|| "Ready".to_owned());
    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.75rem;",
            user_menu::UserMenu {
                profile: user_menu::UserProfileInfo::new("Amina Malik", "amina@adoreka.dev").role("Admin"),
                items: vec![
                    user_menu::UserMenuItem::new("profile", "Profile"),
                    user_menu::UserMenuItem::new("billing", "Billing").badge("Pro"),
                ],
                on_action: move |id: String| last.set(format!("Action: {id}")),
                on_sign_out: move |()| last.set("Signed out".to_owned()),
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "{last.read()}" }
        }
    }
}
