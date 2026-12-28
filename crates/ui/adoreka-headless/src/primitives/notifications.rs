//! Headless notification popover primitive with unread counting.

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    RovingState, aria_bool, data_flag, dom, merge_attributes, use_escape_layer,
    use_outside_dismiss_when, use_roving_state, use_unique_id,
};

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

fn close_and_restore(
    mut open: Signal<bool>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    trigger_id: Signal<String>,
) {
    open.set(false);
    let mounted = trigger_mounted.try_peek().ok().and_then(|g| g.clone());
    let tid = trigger_id.try_peek().ok().map(|s| s.clone()).unwrap_or_default();
    dom::focus_mounted(mounted, &tid);
}

fn handle_notification_keydown(
    idx: usize,
    evt: &KeyboardEvent,
    roving: RovingState,
    open: Signal<bool>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    trigger_id: Signal<String>,
) {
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
            close_and_restore(open, trigger_mounted, trigger_id);
        }
        _ => {}
    }
}

#[derive(Clone, Copy)]
struct PanelHandlers {
    open: Signal<bool>,
    roving: RovingState,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    trigger_id: Signal<String>,
    on_mark_all_read: Option<EventHandler<()>>,
    on_select: Option<EventHandler<String>>,
    on_footer_click: Option<EventHandler<()>>,
}

fn render_panel(
    panel_id: &str,
    items: Vec<NotificationItem>,
    unread: usize,
    footer_label: Option<String>,
    h: &PanelHandlers,
) -> Element {
    let h = *h;
    rsx! {
        div {
            id: panel_id.to_owned(),
            role: "dialog",
            aria_modal: "false",
            "aria-label": "Notifications",
            "data-slot": "notification-panel",
            div {
                "data-slot": "notification-header",
                span { "Notifications" }
                if unread > 0 && let Some(handler) = h.on_mark_all_read {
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
                    for (idx, item) in items.into_iter().enumerate() {
                        {
                            let item_id = item.id.clone();
                            let dom_id = format!("{panel_id}-item-{idx}");
                            let tab_index = if h.roving.is_tab_stop(idx) { "0" } else { "-1" };
                            rsx! {
                                li {
                                    key: "{item_id}",
                                    "data-slot": "notification-item",
                                    "data-kind": item.kind.as_str(),
                                    "data-unread": data_flag(item.unread),
                                    button {
                                        id: dom_id,
                                        r#type: "button",
                                        tabindex: tab_index,
                                        onmounted: move |evt| h.roving.register_mounted(idx, evt.data()),
                                        onfocus: move |_| h.roving.set_focused(idx),
                                        onclick: move |_| if let Some(handler) = h.on_select {
                                            handler.call(item_id.clone());
                                        },
                                        onkeydown: move |evt| handle_notification_keydown(
                                            idx, &evt, h.roving, h.open, h.trigger_mounted, h.trigger_id,
                                        ),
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
                    onclick: move |_| if let Some(handler) = h.on_footer_click { handler.call(()); },
                    {label}
                }
            }
        }
    }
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
    let root_id = use_unique_id();
    use_sync_explicit_id(root_id, &attributes);
    let trigger_id = use_unique_id();
    let trigger_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let panel_id = use_unique_id()();
    let roving = use_roving_state(0);
    let entries: Vec<(String, bool)> =
        (0..items.len()).map(|i| (format!("{panel_id}-item-{i}"), false)).collect();
    roving.sync_items(entries);
    use_escape_layer(open, move || close_and_restore(open, trigger_mounted, trigger_id));
    use_outside_dismiss_when(root_id, open, move || open.set(false));

    let unread = unread_notification_count(&items);
    let trigger_label = if unread == 0 {
        "Notifications".to_owned()
    } else {
        format!("{unread} unread notifications")
    };
    let merged = merge_attributes(vec![
        vec![Attribute::new("id", root_id.read().clone(), None, false)],
        attributes,
    ]);
    let handlers = PanelHandlers {
        open,
        roving,
        trigger_mounted,
        trigger_id,
        on_mark_all_read,
        on_select,
        on_footer_click,
    };

    let controls_id = open().then_some(panel_id.clone());

    rsx! {
        div {
            "data-slot": "notification-popover",
            "data-open": data_flag(open()),
            onkeydown: move |evt| {
                if evt.key() == Key::Named(NamedKey::Escape) && open() {
                    evt.prevent_default();
                    close_and_restore(open, trigger_mounted, trigger_id);
                }
            },
            ..merged,
            button {
                id: trigger_id.read().clone(),
                r#type: "button",
                "aria-label": trigger_label,
                aria_haspopup: "dialog",
                aria_expanded: aria_bool(open()),
                aria_controls: controls_id,
                "data-slot": "notification-trigger",
                onmounted: move |evt| { let mut tm = trigger_mounted; tm.set(Some(evt.data())); },
                onclick: move |_| open.set(!open()),
                onkeydown: move |evt: KeyboardEvent| {
                    if evt.key() == Key::Named(NamedKey::ArrowDown) && !open() {
                        evt.prevent_default();
                        open.set(true);
                        roving.focus_first();
                    }
                },
                span { "data-slot": "notification-badge", "{unread}" }
            }
            if open() {
                {render_panel(&panel_id, items, unread, footer_label, &handlers)}
            }
        }
    }
}
