//! Headless command-palette modal primitive with keyboard-navigable listbox.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::{extract_id_attr, use_sync_explicit_id};
use crate::core::{
    aria_bool, data_flag, merge_attributes, use_escape_layer, use_focus_trap,
    use_outside_scroll_lock, use_unique_id,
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
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return items.to_vec();
    }
    items
        .iter()
        .filter(|item| {
            item.label.to_lowercase().contains(&needle)
                || item.group.to_lowercase().contains(&needle)
                || item.subtitle.as_deref().is_some_and(|s| s.to_lowercase().contains(&needle))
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
    let listbox_id_sig = use_unique_id();
    let dialog_id = use_unique_id();
    use_sync_explicit_id(dialog_id, &attributes);
    let mut open_sig = use_signal(|| open);
    let mut on_close_sig = use_signal(|| on_close);
    let mut items_sig = use_signal(|| items.clone());
    use_effect(use_reactive!(|(open, on_close, items)| {
        if *open_sig.peek() != open {
            open_sig.set(open);
            if open {
                query.set(String::new());
                active_idx.set(0);
            }
        }
        if *on_close_sig.peek() != on_close {
            on_close_sig.set(on_close);
        }
        if *items_sig.peek() != items {
            items_sig.set(items);
        }
    }));
    let filtered = use_memo(move || filter_command_items(&items_sig.read(), &query.read()));
    use_escape_layer(open_sig, move || {
        if open_sig()
            && let Some(handler) = *on_close_sig.peek()
        {
            handler.call(());
        }
    });
    use_focus_trap(dialog_id, open_sig);
    use_outside_scroll_lock(dialog_id, open_sig);

    if !open {
        return rsx! {};
    }
    let listbox_id = listbox_id_sig.read().clone();
    let did = extract_id_attr(&attributes).unwrap_or_else(|| dialog_id.read().clone());
    let filtered_items = filtered.read().clone();
    let count = filtered_items.len();
    let has_results = count > 0;
    let clamped_idx = if has_results { active_idx().min(count - 1) } else { 0 };
    let filtered_ids: Vec<String> = filtered_items.iter().map(|i| i.id.clone()).collect();
    let active_descendant = has_results.then(|| format!("{listbox_id}-opt-{clamped_idx}"));
    let merged_attrs = merge_attributes(vec![
        vec![
            Attribute::new("id", did, None, false),
            Attribute::new("role", "dialog", None, false),
            Attribute::new("tabindex", "-1", None, false),
            Attribute::new("aria-modal", aria_bool(true), None, false),
            Attribute::new("aria-label", "Command palette", None, false),
        ],
        attributes,
    ]);

    rsx! {
        div {
            "data-slot": "command-palette-portal",
            onkeydown: move |evt| {
                handle_palette_keydown(&evt, count, clamped_idx, &filtered_ids, active_idx, on_select);
            },
            div {
                role: "presentation",
                "data-slot": "command-palette-backdrop",
                onclick: move |_| {
                    if let Some(handler) = on_close {
                        handler.call(());
                    }
                },
                // Escape dismissal is handled by `use_escape_layer` and the dialog fallback.
                onkeydown: move |_| {},
            }
            div {
                "data-slot": "command-palette",
                onkeydown: move |evt| handle_palette_escape_fallback(&evt, on_close_sig),
                ..merged_attrs,
                div {
                    "data-slot": "command-palette-search",
                    input {
                        r#type: "search",
                        role: "combobox",
                        aria_expanded: aria_bool(has_results),
                        aria_controls: has_results.then(|| listbox_id.clone()),
                        aria_activedescendant: active_descendant,
                        "aria-label": "Search commands",
                        placeholder,
                        value: query(),
                        oninput: move |evt| {
                            query.set(evt.value());
                            active_idx.set(0);
                        },
                    }
                }
                if !has_results {
                    p { role: "status", "data-slot": "command-palette-empty", {empty_text} }
                } else {
                    {render_command_list(&listbox_id, filtered_items, clamped_idx, on_select)}
                }
            }
        }
    }
}

fn handle_palette_escape_fallback(
    evt: &KeyboardEvent,
    on_close_sig: Signal<Option<EventHandler<()>>>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    if evt.key() == Key::Named(NamedKey::Escape) {
        evt.prevent_default();
        evt.stop_propagation();
        if let Some(handler) = *on_close_sig.peek() {
            handler.call(());
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (evt, on_close_sig);
}

fn handle_palette_keydown(
    evt: &KeyboardEvent,
    count: usize,
    clamped_idx: usize,
    filtered_ids: &[String],
    mut active_idx: Signal<usize>,
    on_select: Option<EventHandler<String>>,
) {
    match evt.key() {
        Key::Named(NamedKey::ArrowDown) if count > 0 => {
            evt.prevent_default();
            active_idx.set((clamped_idx + 1) % count);
        }
        Key::Named(NamedKey::ArrowUp) if count > 0 => {
            evt.prevent_default();
            active_idx.set(if clamped_idx == 0 { count - 1 } else { clamped_idx - 1 });
        }
        Key::Named(NamedKey::Home) if count > 0 => {
            evt.prevent_default();
            active_idx.set(0);
        }
        Key::Named(NamedKey::End) if count > 0 => {
            evt.prevent_default();
            active_idx.set(count - 1);
        }
        Key::Named(NamedKey::Enter) => {
            if let Some(chosen) = filtered_ids.get(clamped_idx).cloned() {
                evt.prevent_default();
                if let Some(handler) = on_select {
                    handler.call(chosen);
                }
            }
        }
        _ => {}
    }
}

fn render_command_list(
    listbox_id: &str,
    filtered: Vec<CommandItem>,
    clamped_idx: usize,
    on_select: Option<EventHandler<String>>,
) -> Element {
    rsx! {
        div {
            id: "{listbox_id}",
            role: "listbox",
            "aria-label": "Commands",
            "data-slot": "command-palette-list",
            for (idx, item) in filtered.into_iter().enumerate() {
                {
                    let selected = idx == clamped_idx;
                    let item_id = item.id.clone();
                    let opt_id = format!("{listbox_id}-opt-{idx}");
                    rsx! {
                        button {
                            key: "{item_id}",
                            id: "{opt_id}",
                            r#type: "button",
                            role: "option",
                            tabindex: "-1",
                            aria_selected: aria_bool(selected),
                            "data-slot": "command-palette-item",
                            "data-active": data_flag(selected),
                            "data-group": item.group,
                            onclick: move |_| {
                                if let Some(handler) = on_select { handler.call(item_id.clone()); }
                            },
                            if let Some(icon) = item.icon { span { aria_hidden: "true", {icon} } }
                            span { "data-slot": "command-palette-label", {item.label} }
                            if let Some(sub) = item.subtitle { span { "data-slot": "command-palette-subtitle", {sub} } }
                            if let Some(shortcut) = item.shortcut {
                                kbd { "data-slot": "command-palette-shortcut", {shortcut} }
                            } else if !item.keys.is_empty() {
                                for (kidx, key_label) in item.keys.into_iter().enumerate() {
                                    kbd { key: "{kidx}", "data-slot": "command-palette-shortcut", {key_label} }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
