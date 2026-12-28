//! Accessible command palette / action menu primitives (`role="combobox"`, `role="listbox"`).

use std::collections::HashMap;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    RovingState, roving_first_enabled, roving_last_enabled, roving_next_enabled, use_roving_state,
    use_unique_id,
};

mod items;

pub use items::{
    Empty, EmptyProps, Group, GroupLabel, GroupLabelProps, GroupProps, Item, ItemProps, Separator,
    SeparatorProps,
};

pub(crate) type VisibleMap = HashMap<usize, (String, bool)>;

#[derive(Clone, Copy)]
pub(crate) struct CommandCtx {
    pub(crate) query: Signal<String>,
    pub(crate) roving: RovingState,
    pub(crate) list_id: Signal<String>,
    pub(crate) on_select: Signal<Callback<String>>,
    pub(crate) visible_items: Signal<VisibleMap>,
}

/// Returns a reactive reader for the current search query inside [`Root`].
pub fn use_command_query() -> Memo<String> {
    let ctx = use_context::<CommandCtx>();
    use_memo(move || ctx.query.read().clone())
}

pub(crate) fn item_matches_query(
    q: &str,
    value: &str,
    label: Option<&str>,
    keywords: Option<&str>,
) -> bool {
    let needle = q.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    value.to_lowercase().contains(&needle)
        || label.is_some_and(|l| l.to_lowercase().contains(&needle))
        || keywords.is_some_and(|k| k.to_lowercase().contains(&needle))
}

pub(crate) fn active_enabled_entry(items: &VisibleMap, focused: usize) -> Option<(usize, String)> {
    if let Some((val, false)) = items.get(&focused) {
        return Some((focused, val.clone()));
    }
    items
        .iter()
        .filter(|(_, (_, d))| !*d)
        .min_by_key(|(i, _)| *i)
        .map(|(i, (v, _))| (*i, v.clone()))
}

pub(crate) fn sync_visible_slot(
    mut visible_items: Signal<VisibleMap>,
    index: usize,
    value: &str,
    disabled: bool,
    matches: bool,
) {
    let needs_change = match (matches, visible_items.peek().get(&index)) {
        (true, Some((cur_v, cur_d))) => cur_v != value || *cur_d != disabled,
        (true, None) | (false, Some(_)) => true,
        (false, None) => false,
    };
    if needs_change {
        let mut map = visible_items.write();
        if matches {
            map.insert(index, (value.to_owned(), disabled));
        } else {
            map.remove(&index);
        }
    }
}

pub(crate) fn remove_visible_slot(mut visible_items: Signal<VisibleMap>, idx: usize, value: &str) {
    let hit = visible_items.try_peek().ok().and_then(|m| m.get(&idx).map(|(v, _)| v == value));
    if hit == Some(true)
        && let Ok(mut map) = visible_items.try_write()
    {
        map.remove(&idx);
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Callback invoked when any command [`Item`] is selected.
    #[props(default)]
    pub on_select: Callback<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Input`], [`List`], and groups.
    pub children: Element,
}

/// Top-level command palette container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let query = use_signal(String::new);
    let roving = use_roving_state(0);
    let list_id = use_unique_id();
    let visible_items = use_signal(HashMap::new);
    let on_select_prop = props.on_select;
    let mut on_select = use_signal(|| on_select_prop);
    use_effect(use_reactive!(|(on_select_prop,)| {
        if *on_select.peek() != on_select_prop {
            on_select.set(on_select_prop);
        }
    }));
    use_context_provider(|| CommandCtx { query, roving, list_id, on_select, visible_items });
    rsx! { div { "data-slot": "command", ..props.attributes, {props.children} } }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Placeholder text.
    #[props(default = "Type a command or search...".to_string())]
    pub placeholder: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

fn sorted_visible_entries(items: &VisibleMap) -> Vec<(usize, bool)> {
    let mut entries: Vec<(usize, bool)> = items.iter().map(|(&idx, (_, d))| (idx, *d)).collect();
    entries.sort_by_key(|(idx, _)| *idx);
    entries
}

fn handle_input_keydown(evt: &KeyboardEvent, ctx: &CommandCtx) {
    let cur = *ctx.roving.focused_index.peek();
    let (sorted, active) = {
        let items = ctx.visible_items.peek();
        (sorted_visible_entries(&items), active_enabled_entry(&items, cur))
    };
    if matches!(evt.key(), Key::Named(NamedKey::Enter)) {
        if let Some((_, selected)) = active {
            evt.prevent_default();
            ctx.on_select.peek().call(selected);
        }
        return;
    }
    if sorted.is_empty() {
        return;
    }
    let disabled_flags: Vec<bool> = sorted.iter().map(|(_, d)| *d).collect();
    let cur_pos =
        active.and_then(|(idx, _)| sorted.iter().position(|(i, _)| *i == idx)).unwrap_or(0);
    let next_pos = match evt.key() {
        Key::Named(NamedKey::ArrowDown) => roving_next_enabled(cur_pos, &disabled_flags, 1, true),
        Key::Named(NamedKey::ArrowUp) => roving_next_enabled(cur_pos, &disabled_flags, -1, true),
        Key::Named(NamedKey::Home) => roving_first_enabled(&disabled_flags),
        Key::Named(NamedKey::End) => roving_last_enabled(&disabled_flags),
        _ => return,
    };
    evt.prevent_default();
    if let Some(&(target, false)) = sorted.get(next_pos) {
        ctx.roving.set_focused(target);
    }
}

/// Search input controlling command list highlight (`role="combobox"`).
#[component]
pub fn Input(props: InputProps) -> Element {
    let mut ctx = use_context::<CommandCtx>();
    let lid = ctx.list_id.read().clone();
    let val = ctx.query.read().clone();
    let focused = *ctx.roving.focused_index.read();
    let active_desc = active_enabled_entry(&ctx.visible_items.read(), focused)
        .map(|(idx, _)| ctx.roving.item_id(idx));
    rsx! {
        input {
            r#type: "text",
            role: "combobox",
            aria_autocomplete: "list",
            aria_expanded: "true",
            aria_controls: "{lid}",
            aria_activedescendant: active_desc,
            value: "{val}",
            placeholder: "{props.placeholder}",
            "data-slot": "command-input",
            oninput: move |evt| {
                ctx.query.set(evt.value());
                ctx.roving.set_focused(0);
            },
            onkeydown: move |evt| handle_input_keydown(&evt, &ctx),
            ..props.attributes,
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child groups, items, and empty state.
    pub children: Element,
}

/// Command listbox container (`role="listbox"`).
#[component]
pub fn List(props: ListProps) -> Element {
    let ctx = use_context::<CommandCtx>();
    let lid = ctx.list_id.read().clone();
    rsx! { div { id: "{lid}", role: "listbox", "data-slot": "command-list", ..props.attributes, {props.children} } }
}
