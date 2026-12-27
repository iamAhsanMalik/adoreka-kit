//! Headless command-palette modal primitive with keyboard-navigable listbox.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    aria_bool, data_flag, use_escape_layer, use_focus_trap, use_outside_scroll_lock, use_unique_id,
};

/// Single searchable action inside [`CommandPaletteFrame`].
#[derive(Debug, Clone, PartialEq)]
pub struct CommandItem {
    /// Stable command identifier emitted via `on_select`.
    pub id: String,
    /// Primary display label.
    pub label: String,
    /// Group heading used to categorize commands.
    pub group: String,
    /// Optional secondary description.
    pub subtitle: Option<String>,
    /// Optional decorative icon element.
    pub icon: Option<Element>,
    /// Optional compact shortcut label (for example `"⌘K"`).
    pub shortcut: Option<String>,
    /// Individual shortcut key tokens.
    pub keys: Vec<String>,
}

impl CommandItem {
    /// Creates a new command entry.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>, group: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            group: group.into(),
            subtitle: None,
            icon: None,
            shortcut: None,
            keys: Vec::new(),
        }
    }

    /// Sets the secondary description text.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Attaches a decorative leading icon.
    #[must_use]
    pub fn icon(mut self, icon: Element) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the formatted shortcut hint string.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Sets individual keyboard key labels.
    #[must_use]
    pub fn keys(mut self, keys: Vec<&str>) -> Self {
        self.keys = keys.into_iter().map(ToOwned::to_owned).collect();
        self
    }
}

/// Filters command items case-insensitively by label, group, or subtitle.
#[must_use]
pub fn filter_command_items(items: &[CommandItem], query: &str) -> Vec<CommandItem> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return items.to_vec();
    }
    items
        .iter()
        .filter(|item| {
            item.label.to_ascii_lowercase().contains(&needle)
                || item.group.to_ascii_lowercase().contains(&needle)
                || item
                    .subtitle
                    .as_deref()
                    .is_some_and(|s| s.to_ascii_lowercase().contains(&needle))
        })
        .cloned()
        .collect()
}

/// Keyboard-driven modal command palette with combobox search and listbox results.
#[component]
pub fn CommandPaletteFrame(
    /// Controls whether the palette dialog is mounted.
    open: bool,
    /// Available command items.
    items: Vec<CommandItem>,
    /// Placeholder text in the search input.
    #[props(default = "Type a command or search...".to_owned())]
    placeholder: String,
    /// Empty-results status message.
    #[props(default = "No commands found.".to_owned())]
    empty_text: String,
    /// Called when the user closes the palette or presses Escape.
    #[props(default)]
    on_close: Option<EventHandler<()>>,
    /// Called with the chosen command's `id`.
    #[props(default)]
    on_select: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the dialog container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut query = use_signal(String::new);
    let mut active_idx = use_signal(|| 0usize);
    let listbox_id = use_unique_id()();
    let dialog_id = use_unique_id();
    let mut open_sig = use_signal(|| open);
    use_effect(use_reactive!(|(open,)| {
        if *open_sig.peek() != open {
            open_sig.set(open);
        }
    }));
    use_escape_layer(open_sig, move || {
        if open_sig()
            && let Some(handler) = on_close
        {
            handler.call(());
        }
    });
    use_focus_trap(dialog_id, open_sig);
    use_outside_scroll_lock(dialog_id, open_sig);

    if !open {
        return rsx! {};
    }
    let did = dialog_id.read().clone();

    let filtered = filter_command_items(&items, &query());
    let count = filtered.len();
    let clamped_idx = if count == 0 { 0 } else { active_idx().min(count - 1) };
    let filtered_ids: Vec<String> = filtered.iter().map(|i| i.id.clone()).collect();

    rsx! {
        div {
            "data-slot": "command-palette-portal",
            onkeydown: move |evt| match evt.key() {
                Key::Named(NamedKey::Escape) => {
                    evt.prevent_default();
                    if let Some(handler) = on_close {
                        handler.call(());
                    }
                }
                Key::Named(NamedKey::ArrowDown) if count > 0 => {
                    evt.prevent_default();
                    active_idx.set((clamped_idx + 1) % count);
                }
                Key::Named(NamedKey::ArrowUp) if count > 0 => {
                    evt.prevent_default();
                    active_idx.set(if clamped_idx == 0 { count - 1 } else { clamped_idx - 1 });
                }
                Key::Named(NamedKey::Enter) if !filtered_ids.is_empty() => {
                    evt.prevent_default();
                    let chosen = filtered_ids[clamped_idx].clone();
                    if let Some(handler) = on_select {
                        handler.call(chosen);
                    }
                }
                _ => {}
            },
            div {
                role: "presentation",
                "data-slot": "command-palette-backdrop",
                onclick: move |_| {
                    if let Some(handler) = on_close {
                        handler.call(());
                    }
                },
                onkeydown: move |evt| {
                    if evt.key() == Key::Named(NamedKey::Escape) {
                        evt.prevent_default();
                        if let Some(handler) = on_close {
                            handler.call(());
                        }
                    }
                },
            }
            div {
                id: "{did}",
                role: "dialog",
                aria_modal: aria_bool(true),
                "aria-label": "Command palette",
                "data-slot": "command-palette",
                ..attributes,
                div {
                    "data-slot": "command-palette-search",
                    input {
                        r#type: "search",
                        role: "combobox",
                        aria_expanded: aria_bool(true),
                        aria_controls: listbox_id.clone(),
                        "aria-label": "Search commands",
                        placeholder,
                        value: query(),
                        oninput: move |evt| {
                            query.set(evt.value());
                            active_idx.set(0);
                        },
                    }
                }
                if filtered.is_empty() {
                    p { role: "status", "data-slot": "command-palette-empty", {empty_text} }
                } else {
                    div {
                        id: listbox_id.clone(),
                        role: "listbox",
                        "aria-label": "Commands",
                        "data-slot": "command-palette-list",
                        for (idx, item) in filtered.into_iter().enumerate() {
                            {
                                let selected = idx == clamped_idx;
                                let item_id = item.id.clone();
                                rsx! {
                                    button {
                                        key: "{item_id}",
                                        r#type: "button",
                                        role: "option",
                                        aria_selected: aria_bool(selected),
                                        "data-slot": "command-palette-item",
                                        "data-active": data_flag(selected),
                                        "data-group": item.group,
                                        onclick: move |_| {
                                            if let Some(handler) = on_select {
                                                handler.call(item_id.clone());
                                            }
                                        },
                                        if let Some(icon) = item.icon {
                                            span { aria_hidden: "true", {icon} }
                                        }
                                        span { "data-slot": "command-palette-label", {item.label} }
                                        if let Some(sub) = item.subtitle {
                                            span { "data-slot": "command-palette-subtitle", {sub} }
                                        }
                                        if let Some(shortcut) = item.shortcut {
                                            kbd { "data-slot": "command-palette-shortcut", {shortcut} }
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
