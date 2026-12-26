//! Headless notification popover primitive with unread counting.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_unique_id};

/// Semantic severity kind emitted via `data-kind` on a [`NotificationItem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NotificationKind {
    /// Informational notification.
    #[default]
    Info,
    /// Success confirmation notification.
    Success,
    /// Warning notification.
    Warning,
    /// Error or failure notification.
    Error,
}

impl NotificationKind {
    /// Returns the canonical lowercase kind token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// Single notification record rendered inside [`NotificationPopover`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationItem {
    /// Stable notification identifier passed to `on_select`.
    pub id: String,
    /// Short headline text.
    pub title: String,
    /// Relative or formatted timestamp string.
    pub time: String,
    /// Optional supporting description.
    pub description: Option<String>,
    /// Severity kind token.
    pub kind: NotificationKind,
    /// Marks the item as unread when `true`.
    pub unread: bool,
}

impl NotificationItem {
    /// Creates a new informational unread notification.
    #[must_use]
    pub fn new(id: impl Into<String>, title: impl Into<String>, time: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            time: time.into(),
            description: None,
            kind: NotificationKind::Info,
            unread: true,
        }
    }

    /// Sets the supporting description text.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the notification severity kind.
    #[must_use]
    pub const fn kind(mut self, kind: NotificationKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets whether the notification is unread.
    #[must_use]
    pub const fn unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }
}

/// Counts how many items in `items` are marked unread.
#[must_use]
pub fn unread_notification_count(items: &[NotificationItem]) -> usize {
    items.iter().filter(|item| item.unread).count()
}

/// Accessible notification bell trigger and popover panel.
#[component]
pub fn NotificationPopover(
    /// Notification entries rendered inside the panel.
    items: Vec<NotificationItem>,
    /// Starts expanded when `true`.
    #[props(default = false)]
    default_open: bool,
    /// Optional footer action label (for example `"View all notifications"`).
    #[props(default)]
    footer_label: Option<String>,
    /// Invoked when the user clicks "Mark all read".
    #[props(default)]
    on_mark_all_read: Option<EventHandler<()>>,
    /// Invoked with the selected notification id.
    #[props(default)]
    on_select: Option<EventHandler<String>>,
    /// Invoked when the footer button is clicked.
    #[props(default)]
    on_footer_click: Option<EventHandler<()>>,
    /// Additional attributes forwarded to the outer container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut open = use_signal(|| default_open);
    let panel_id = use_unique_id()();
    let unread = unread_notification_count(&items);
    let trigger_label = if unread == 0 {
        "Notifications".to_owned()
    } else {
        format!("Notifications ({unread} unread)")
    };

    rsx! {
        div {
            "data-slot": "notification-popover",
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
                "aria-label": trigger_label,
                aria_haspopup: "dialog",
                aria_expanded: aria_bool(open()),
                aria_controls: panel_id.clone(),
                "data-slot": "notification-trigger",
                onclick: move |_| open.set(!open()),
                span { "data-slot": "notification-badge", "{unread}" }
            }
            if open() {
                div {
                    id: panel_id.clone(),
                    role: "region",
                    "aria-label": "Notifications",
                    "data-slot": "notification-panel",
                    div {
                        "data-slot": "notification-header",
                        span { "Notifications" }
                        if unread > 0 && let Some(handler) = on_mark_all_read {
                            button {
                                r#type: "button",
                                "data-slot": "notification-mark-all",
                                onclick: move |_| handler.call(()),
                                "Mark all read"
                            }
                        }
                    }
                    if items.is_empty() {
                        p { role: "status", "data-slot": "notification-empty", "No notifications." }
                    } else {
                        ul {
                            "data-slot": "notification-list",
                            for item in items {
                                {
                                    let item_id = item.id.clone();
                                    rsx! {
                                        li {
                                            key: "{item_id}",
                                            "data-slot": "notification-item",
                                            "data-kind": item.kind.as_str(),
                                            "data-unread": data_flag(item.unread),
                                            button {
                                                r#type: "button",
                                                onclick: move |_| {
                                                    if let Some(handler) = on_select {
                                                        handler.call(item_id.clone());
                                                    }
                                                },
                                                span { "data-slot": "notification-title", {item.title} }
                                                span { "data-slot": "notification-time", {item.time} }
                                                if let Some(desc) = item.description {
                                                    span { "data-slot": "notification-description", {desc} }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(label) = footer_label {
                        button {
                            r#type: "button",
                            "data-slot": "notification-footer",
                            onclick: move |_| {
                                if let Some(handler) = on_footer_click {
                                    handler.call(());
                                }
                            },
                            {label}
                        }
                    }
                }
            }
        }
    }
}
