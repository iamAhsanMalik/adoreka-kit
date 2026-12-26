//! Headless mobile bottom-navigation bar primitive.

use dioxus::prelude::*;

use crate::core::data_flag;

/// Single tab button entry inside [`MobileBottomNav`].
#[derive(Debug, Clone, PartialEq)]
pub struct MobileNavItem {
    /// Stable route/tab identifier passed to `on_select`.
    pub id: String,
    /// Short visible label.
    pub label: String,
    /// Optional decorative icon element.
    pub icon: Option<Element>,
    /// Marks this tab as the current page via `aria-current="page"`.
    pub active: bool,
    /// Flags an emphasized primary/accent action tab.
    pub accent: bool,
}

impl MobileNavItem {
    /// Creates a mobile navigation item with an icon element.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>, icon: Element) -> Self {
        Self { id: id.into(), label: label.into(), icon: Some(icon), active: false, accent: false }
    }

    /// Creates a mobile navigation item without an icon.
    #[must_use]
    pub fn without_icon(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), icon: None, active: false, accent: false }
    }

    /// Marks the item as active when `true`.
    #[must_use]
    pub const fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Marks the item as accented when `true`.
    #[must_use]
    pub const fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }
}

/// Accessible bottom navigation bar for compact mobile viewports.
#[component]
pub fn MobileBottomNav(
    /// Ordered navigation entries.
    items: Vec<MobileNavItem>,
    /// Accessible name for the `<nav>` landmark.
    #[props(default = "Mobile navigation".to_owned())]
    aria_label: String,
    /// Called with the chosen item's `id`.
    #[props(default)]
    on_select: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the `<nav>` container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        nav {
            "aria-label": aria_label,
            "data-slot": "mobile-bottom-nav",
            ..attributes,
            for item in items {
                {
                    let item_id = item.id.clone();
                    rsx! {
                        button {
                            key: "{item_id}",
                            r#type: "button",
                            aria_current: item.active.then_some("page"),
                            "data-slot": "mobile-bottom-nav-item",
                            "data-active": data_flag(item.active),
                            "data-accent": data_flag(item.accent),
                            onclick: move |_| {
                                if let Some(handler) = on_select {
                                    handler.call(item_id.clone());
                                }
                            },
                            if let Some(icon) = item.icon {
                                span { "data-slot": "mobile-bottom-nav-icon", aria_hidden: "true", {icon} }
                            }
                            span { "data-slot": "mobile-bottom-nav-label", {item.label} }
                        }
                    }
                }
            }
        }
    }
}
