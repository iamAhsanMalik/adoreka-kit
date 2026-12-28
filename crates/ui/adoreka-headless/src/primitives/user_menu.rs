//! Headless user-account menu primitive with profile trigger and menu actions.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    RovingState, aria_bool, data_flag, merge_attributes, use_escape_layer,
    use_outside_dismiss_when, use_roving_state, use_unique_id,
};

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
    let root_id = use_unique_id();
    use_sync_explicit_id(root_id, &attributes);
    let menu_id = use_unique_id()();
    let roving = use_roving_state(0);
    let has_items = !items.is_empty();
    let sign_out_idx = items.len();
    let total_items = sign_out_idx + usize::from(on_sign_out.is_some());
    roving.sync_items((0..total_items).map(|i| (roving.item_id(i), false)).collect());
    use_outside_dismiss_when(root_id, open, move || {
        if open() {
            open.set(false);
        }
    });
    use_escape_layer(open, move || {
        if open() {
            open.set(false);
        }
    });
    let initials = profile.resolved_initials();
    let safe_avatar_url =
        profile.avatar_url.as_deref().and_then(crate::core::sanitize::sanitize_resource_url);
    let rid = root_id.read().clone();
    let merged = merge_attributes(vec![vec![Attribute::new("id", rid, None, false)], attributes]);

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
            ..merged,
            button {
                r#type: "button",
                aria_haspopup: "menu",
                aria_expanded: aria_bool(open()),
                aria_controls: menu_id.clone(),
                "data-slot": "user-menu-trigger",
                onclick: move |_| open.set(!open()),
                onkeydown: move |evt| {
                    if open() {
                        match evt.key() {
                            Key::Named(NamedKey::ArrowDown) => {
                                evt.prevent_default();
                                roving.focus_first();
                            }
                            Key::Named(NamedKey::ArrowUp) => {
                                evt.prevent_default();
                                roving.focus_last();
                            }
                            _ => {}
                        }
                    }
                },
                if let Some(url) = safe_avatar_url {
                    img { src: url, alt: "", "data-slot": "user-menu-avatar" }
                } else {
                    span { "data-slot": "user-menu-initials", aria_hidden: "true", {initials} }
                }
                span { "data-slot": "user-menu-name", {profile.name.clone()} }
            }
            if open() {
                div {
                    "data-slot": "user-menu-popup",
                    div {
                        "data-slot": "user-menu-header",
                        span { "data-slot": "user-menu-header-name", {profile.name.clone()} }
                        span { "data-slot": "user-menu-header-email", {profile.email} }
                        if let Some(role) = profile.role {
                            span { "data-slot": "user-menu-header-role", {role} }
                        }
                    }
                    div {
                        id: menu_id.clone(),
                        role: "menu",
                        aria_orientation: "vertical",
                        "aria-label": "User account",
                        style: "display: flex; flex-direction: column;",
                        for (idx, item) in items.into_iter().enumerate() {
                            {render_menu_item(idx, item, open, roving, on_action)}
                        }
                        if let Some(handler) = on_sign_out {
                            if has_items {
                                div { role: "separator", aria_orientation: "horizontal" }
                            }
                            button {
                                id: "{roving.item_id(sign_out_idx)}",
                                r#type: "button",
                                role: "menuitem",
                                tabindex: if roving.is_tab_stop(sign_out_idx) { "0" } else { "-1" },
                                "data-slot": "user-menu-sign-out",
                                onmounted: move |evt| {
                                    roving.register_mounted(sign_out_idx, evt.data());
                                },
                                onfocus: move |_| roving.set_focused(sign_out_idx),
                                onkeydown: move |evt| {
                                    handle_menu_key(&evt, sign_out_idx, roving, open);
                                },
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
}

fn render_menu_item(
    idx: usize,
    item: UserMenuItem,
    mut open: Signal<bool>,
    roving: RovingState,
    on_action: Option<EventHandler<String>>,
) -> Element {
    let item_id = item.id.clone();
    let dom_id = roving.item_id(idx);
    let tab_index = if roving.is_tab_stop(idx) { "0" } else { "-1" };
    rsx! {
        button {
            key: "{item_id}",
            id: "{dom_id}",
            r#type: "button",
            role: "menuitem",
            tabindex: "{tab_index}",
            "data-slot": "user-menu-item",
            onmounted: move |evt| roving.register_mounted(idx, evt.data()),
            onfocus: move |_| roving.set_focused(idx),
            onkeydown: move |evt| handle_menu_key(&evt, idx, roving, open),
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

fn handle_menu_key(evt: &KeyboardEvent, idx: usize, roving: RovingState, mut open: Signal<bool>) {
    match evt.key() {
        Key::Named(NamedKey::ArrowDown) => {
            evt.prevent_default();
            roving.focus_move(idx, 1, true);
        }
        Key::Named(NamedKey::ArrowUp) => {
            evt.prevent_default();
            roving.focus_move(idx, -1, true);
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            roving.focus_first();
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            roving.focus_last();
        }
        Key::Named(NamedKey::Escape) => {
            evt.prevent_default();
            open.set(false);
        }
        Key::Named(NamedKey::Tab) => open.set(false),
        _ => {}
    }
}
