//! Headless sidebar navigation frame and compound provider/trigger primitives.

mod compound;
mod studio_header;
mod studio_menu;

use dioxus::prelude::*;

use crate::core::{data_flag, use_unique_id};

pub use compound::{
    SidebarContext, SidebarProvider, SidebarProviderProps, SidebarTrigger, SidebarTriggerProps,
    use_sidebar,
};
pub use studio_header::{StudioContextHeader, StudioContextHeaderProps};
pub use studio_menu::StudioOption;

/// Single navigation link item rendered inside [`SidebarNavSection`].
#[derive(Debug, Clone, PartialEq)]
pub struct SidebarNavItem {
    /// Stable route or item identifier passed to `on_navigate`.
    pub id: String,
    /// Visible navigation label.
    pub label: String,
    /// Optional trailing badge text.
    pub badge: Option<String>,
    /// Marks the item as the active page via `aria-current="page"`.
    pub active: bool,
    /// Disables interaction when `true`.
    pub disabled: bool,
    /// Optional decorative leading icon.
    pub icon: Option<Element>,
}

impl SidebarNavItem {
    /// Creates an enabled, inactive navigation item.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            badge: None,
            active: false,
            disabled: false,
            icon: None,
        }
    }

    /// Sets the trailing badge label.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Marks the item as active when `true`.
    #[must_use]
    pub const fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Disables the item when `true`.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches a decorative leading icon.
    #[must_use]
    pub fn icon(mut self, icon: Element) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Logical group of sidebar navigation items.
#[derive(Debug, Clone, PartialEq)]
pub struct SidebarNavSection {
    /// Stable section key.
    pub id: String,
    /// Optional section heading label.
    pub label: Option<String>,
    /// Ordered navigation items inside this section.
    pub items: Vec<SidebarNavItem>,
}

impl SidebarNavSection {
    /// Creates a new sidebar navigation section.
    #[must_use]
    pub fn new(id: impl Into<String>, items: Vec<SidebarNavItem>) -> Self {
        Self { id: id.into(), label: None, items }
    }

    /// Sets an optional heading label for the section.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

fn sanitize_dom_id_segment(raw: &str) -> String {
    raw.chars().map(|ch| if ch.is_whitespace() { '-' } else { ch }).collect()
}

/// Semantic sidebar navigation frame hosting brand, grouped links, header, and footer slots.
#[component]
pub fn SidebarFrame(
    /// Optional brand mark rendered at the top.
    #[props(default)]
    brand: Option<Element>,
    /// Optional header slot below the brand (such as a switcher).
    #[props(default)]
    header: Option<Element>,
    /// Grouped navigation sections.
    #[props(default)]
    sections: Vec<SidebarNavSection>,
    /// Optional footer slot pinned to the bottom.
    #[props(default)]
    footer: Option<Element>,
    /// Collapses the sidebar into a compact rail state via `data-collapsed`.
    #[props(default = false)]
    collapsed: bool,
    /// Accessible name for the `<nav>` landmark.
    #[props(default = "Sidebar".to_owned())]
    aria_label: String,
    /// Called with the chosen item's `id`.
    #[props(default)]
    on_navigate: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the `<nav>` container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let root_id = use_unique_id();
    let rid = root_id.read().clone();
    let sidebar_ctx = try_use_context::<SidebarContext>();
    let is_collapsed = sidebar_ctx.map_or(collapsed, |ctx| ctx.collapsed());
    rsx! {
        nav {
            id: "{rid}",
            "aria-label": aria_label,
            "data-slot": "sidebar-frame",
            "data-collapsed": data_flag(is_collapsed),
            ..attributes,
            if let Some(brand_node) = brand {
                div { "data-slot": "sidebar-frame-brand", {brand_node} }
            }
            if let Some(header_node) = header {
                div { "data-slot": "sidebar-frame-header", {header_node} }
            }
            div {
                "data-slot": "sidebar-frame-sections",
                for section in sections {
                    {
                        let sec_label_id = section.label.as_ref().map(|_| {
                            format!("{rid}-sec-{}", sanitize_dom_id_segment(&section.id))
                        });
                        rsx! {
                            div {
                                key: "{section.id}",
                                "data-slot": "sidebar-frame-section",
                                if let (Some(sec_label), Some(lbl_id)) = (section.label, sec_label_id.clone()) {
                                    span { id: "{lbl_id}", "data-slot": "sidebar-frame-section-label", {sec_label} }
                                }
                                ul {
                                    aria_labelledby: sec_label_id,
                                    "data-slot": "sidebar-frame-list",
                                    for item in section.items {
                                        {
                                            let item_id = item.id.clone();
                                            let disabled = item.disabled;
                                            rsx! {
                                                li {
                                                    key: "{item_id}",
                                                    "data-slot": "sidebar-frame-item",
                                                    button {
                                                        r#type: "button",
                                                        disabled,
                                                        aria_current: item.active.then_some("page"),
                                                        "data-slot": "sidebar-frame-link",
                                                        "data-active": data_flag(item.active),
                                                        "data-disabled": data_flag(disabled),
                                                        onclick: move |_| {
                                                            if !disabled && let Some(handler) = on_navigate {
                                                                handler.call(item_id.clone());
                                                            }
                                                        },
                                                        if let Some(icon) = item.icon {
                                                            span { aria_hidden: "true", {icon} }
                                                        }
                                                        span { "data-slot": "sidebar-frame-label", {item.label} }
                                                        if let Some(badge) = item.badge {
                                                            span { "data-slot": "sidebar-frame-badge", {badge} }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(footer_node) = footer {
                div { "data-slot": "sidebar-frame-footer", {footer_node} }
            }
        }
    }
}
