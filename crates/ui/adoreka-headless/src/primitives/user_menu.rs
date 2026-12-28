//! Headless user-account menu primitive with profile trigger and menu actions.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_unique_id};

/// Profile summary displayed on the [`UserMenu`] trigger and header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserProfileInfo {
    /// Display name.
    pub name: String,
    /// Primary email address.
    pub email: String,
    /// Optional role label (for example `"Admin"`).
    pub role: Option<String>,
    /// Optional explicit initials override.
    pub initials: Option<String>,
    /// Optional avatar image URL.
    pub avatar_url: Option<String>,
}

impl UserProfileInfo {
    /// Creates a new user profile record.
    #[must_use]
    pub fn new(name: impl Into<String>, email: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            email: email.into(),
            role: None,
            initials: None,
            avatar_url: None,
        }
    }

    /// Sets the role label.
    #[must_use]
    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
        self
    }

    /// Sets explicit fallback initials.
    #[must_use]
    pub fn initials(mut self, initials: impl Into<String>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    /// Sets the avatar image URL.
    #[must_use]
    pub fn avatar_url(mut self, url: impl Into<String>) -> Self {
        self.avatar_url = Some(url.into());
        self
    }

    /// Returns explicit initials or derives up to two uppercase initials from `name`.
    #[must_use]
    pub fn resolved_initials(&self) -> String {
        if let Some(explicit) = &self.initials
            && !explicit.trim().is_empty()
        {
            return explicit.trim().to_owned();
        }
        self.name
            .split_whitespace()
            .filter_map(|part| part.chars().next())
            .take(2)
            .map(|ch| ch.to_ascii_uppercase())
            .collect()
    }
}

/// Single action item inside [`UserMenu`].
#[derive(Debug, Clone, PartialEq)]
pub struct UserMenuItem {
    /// Stable action identifier passed to `on_action`.
    pub id: String,
    /// Visible menuitem label.
    pub label: String,
    /// Optional trailing badge text.
    pub badge: Option<String>,
    /// Optional decorative leading icon.
    pub icon: Option<Element>,
}

impl UserMenuItem {
    /// Creates a new user menu item.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), badge: None, icon: None }
    }

    /// Attaches a trailing badge label.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Attaches a decorative leading icon.
    #[must_use]
    pub fn icon(mut self, icon: Element) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Accessible user profile trigger and dropdown menu.
#[component]
pub fn UserMenu(
    /// Active user profile information.
    profile: UserProfileInfo,
    /// Secondary menu actions (for example Profile, Billing, Settings).
    #[props(default)]
    items: Vec<UserMenuItem>,
    /// Starts with the menu expanded when `true`.
    #[props(default = false)]
    default_open: bool,
    /// Invoked with the selected menuitem id.
    #[props(default)]
    on_action: Option<EventHandler<String>>,
    /// Invoked when the sign-out item is activated.
    #[props(default)]
    on_sign_out: Option<EventHandler<()>>,
    /// Additional attributes forwarded to the outer container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut open = use_signal(|| default_open);
    let menu_id = use_unique_id()();
    let initials = profile.resolved_initials();
    let safe_avatar_url =
        profile.avatar_url.as_deref().and_then(crate::core::sanitize::sanitize_resource_url);

    rsx! {
        div {
            "data-slot": "user-menu",
            "data-open": data_flag(open()),
            onkeydown: move |evt| {
                if evt.key() == Key::Named(NamedKey::Escape) && open() {
                    evt.prevent_default();
                    open.set(false);
                }
            },
            ..attributes,
            button {
                r#type: "button",
                aria_haspopup: "menu",
                aria_expanded: aria_bool(open()),
                aria_controls: menu_id.clone(),
                "data-slot": "user-menu-trigger",
                onclick: move |_| open.set(!open()),
                if let Some(url) = safe_avatar_url {
                    img { src: url, alt: "", "data-slot": "user-menu-avatar" }
                } else {
                    span { "data-slot": "user-menu-initials", aria_hidden: "true", {initials} }
                }
                span { "data-slot": "user-menu-name", {profile.name.clone()} }
            }
            if open() {
                div {
                    id: menu_id.clone(),
                    role: "menu",
                    "aria-label": "User account",
                    "data-slot": "user-menu-popup",
                    div {
                        "data-slot": "user-menu-header",
                        span { "data-slot": "user-menu-header-name", {profile.name.clone()} }
                        span { "data-slot": "user-menu-header-email", {profile.email} }
                        if let Some(role) = profile.role {
                            span { "data-slot": "user-menu-header-role", {role} }
                        }
                    }
                    for item in items {
                        {
                            let item_id = item.id.clone();
                            rsx! {
                                button {
                                    key: "{item_id}",
                                    r#type: "button",
                                    role: "menuitem",
                                    "data-slot": "user-menu-item",
                                    onclick: move |_| {
                                        open.set(false);
                                        if let Some(handler) = on_action {
                                            handler.call(item_id.clone());
                                        }
                                    },
                                    if let Some(icon) = item.icon {
                                        span { aria_hidden: "true", {icon} }
                                    }
                                    span { {item.label} }
                                    if let Some(badge) = item.badge {
                                        span { "data-slot": "user-menu-badge", {badge} }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(handler) = on_sign_out {
                        button {
                            r#type: "button",
                            role: "menuitem",
                            "data-slot": "user-menu-sign-out",
                            onclick: move |_| {
                                open.set(false);
                                handler.call(());
                            },
                            "Sign out"
                        }
                    }
                }
            }
        }
    }
}
