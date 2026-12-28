//! Accessible command palette / action menu primitives (`role="combobox"`, `role="listbox"`).

use std::collections::HashMap;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::{RovingState, aria_bool, data_flag, use_roving_state, use_unique_id};

type VisibleMap = HashMap<usize, (String, bool)>;

#[derive(Clone, Copy)]
struct CommandCtx {
    query: Signal<String>,
    roving: RovingState,
    list_id: Signal<String>,
    on_select: Callback<String>,
    visible_items: Signal<VisibleMap>,
}

/// Returns a reactive reader for the current search query inside [`Root`].
pub fn use_command_query() -> Memo<String> {
    let ctx = use_context::<CommandCtx>();
    use_memo(move || ctx.query.read().clone())
}

fn item_matches_query(q: &str, value: &str, label: Option<&str>, keywords: Option<&str>) -> bool {
    let needle = q.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    value.to_lowercase().contains(&needle)
        || label.is_some_and(|l| l.to_lowercase().contains(&needle))
        || keywords.is_some_and(|k| k.to_lowercase().contains(&needle))
}

fn active_enabled_entry(items: &VisibleMap, focused: usize) -> Option<(usize, String)> {
    if let Some((val, false)) = items.get(&focused) {
        return Some((focused, val.clone()));
    }
    items
        .iter()
        .filter(|(_, (_, d))| !*d)
        .min_by_key(|(i, _)| *i)
        .map(|(i, (v, _))| (*i, v.clone()))
}

fn sync_visible_slot(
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

fn remove_visible_slot(mut visible_items: Signal<VisibleMap>, idx: usize, value: &str) {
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
    use_context_provider(|| CommandCtx {
        query,
        roving,
        list_id,
        on_select: props.on_select,
        visible_items,
    });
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

fn handle_input_keydown(evt: &KeyboardEvent, ctx: &CommandCtx) {
    let cur = *ctx.roving.focused_index.peek();
    let delta = match evt.key() {
        Key::Named(NamedKey::ArrowDown) => Some(1),
        Key::Named(NamedKey::ArrowUp) => Some(-1),
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            ctx.roving.focus_first();
            return;
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            ctx.roving.focus_last();
            return;
        }
        Key::Named(NamedKey::Enter) => {
            if let Some((_, selected)) = active_enabled_entry(&ctx.visible_items.peek(), cur) {
                evt.prevent_default();
                ctx.on_select.call(selected);
            }
            return;
        }
        _ => None,
    };
    if let Some(step) = delta {
        evt.prevent_default();
        ctx.roving.focus_move(cur, step, true);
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

/// Props for [`Empty`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Empty-state message.
    pub children: Element,
}

/// Empty-state message when no commands match the filter.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    let ctx = use_context::<CommandCtx>();
    if !ctx.visible_items.read().is_empty() {
        return rsx! {};
    }
    rsx! { div { "data-slot": "command-empty", ..props.attributes, {props.children} } }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`GroupLabel`] and [`Item`] elements.
    pub children: Element,
}

/// Command section group (`role="group"`).
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! { div { role: "group", "data-slot": "command-group", ..props.attributes, {props.children} } }
}

/// Props for [`GroupLabel`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupLabelProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Group heading.
    pub children: Element,
}

/// Non-interactive group heading.
#[component]
pub fn GroupLabel(props: GroupLabelProps) -> Element {
    rsx! { div { "data-slot": "command-group-label", ..props.attributes, {props.children} } }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Zero-based position inside the command list.
    pub index: usize,
    /// Command identifier emitted on activation.
    pub value: String,
    /// Optional human-readable label used for case-insensitive query filtering.
    #[props(default)]
    pub label: Option<String>,
    /// Optional additional search keywords used for case-insensitive query filtering.
    #[props(default)]
    pub keywords: Option<String>,
    /// Disables this command.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label content.
    pub children: Element,
}

/// Selectable command entry (`role="option"`, `aria-selected`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx = use_context::<CommandCtx>();
    let is_disabled = (props.disabled)();
    let index = props.index;
    let value = props.value.clone();
    let matches = item_matches_query(
        &ctx.query.read(),
        &value,
        props.label.as_deref(),
        props.keywords.as_deref(),
    );
    let item_id = ctx.roving.item_id(index);
    ctx.roving.register(index, item_id.clone(), is_disabled || !matches);
    let mut last_reg = use_hook(|| CopyValue::new(None::<(usize, String)>));
    let eff_val = value.clone();
    use_effect(use_reactive!(|(index, eff_val, is_disabled, matches)| {
        let prev = last_reg.peek().clone();
        if prev.as_ref().is_none_or(|(oi, ov)| *oi != index || ov != &eff_val) {
            last_reg.set(Some((index, eff_val.clone())));
        }
        if let Some((old_idx, old_val)) = prev
            && (old_idx != index || old_val != eff_val)
        {
            remove_visible_slot(ctx.visible_items, old_idx, &old_val);
        }
        sync_visible_slot(ctx.visible_items, index, &eff_val, is_disabled, matches);
    }));
    use_drop(move || {
        if let Some((reg_idx, reg_val)) = last_reg.try_write().ok().and_then(|mut g| g.take()) {
            remove_visible_slot(ctx.visible_items, reg_idx, &reg_val);
        }
    });
    let is_focused = ctx.roving.is_tab_stop(index);
    if !matches {
        return rsx! {};
    }
    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "option",
            aria_selected: aria_bool(is_focused),
            disabled: is_disabled,
            "data-slot": "command-item",
            "data-selected": data_flag(is_focused),
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.roving.set_focused(index),
            onclick: move |_| {
                if !is_disabled {
                    ctx.on_select.call(value.clone());
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual/semantic separator between command groups.
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    rsx! { div { role: "presentation", aria_hidden: "true", "data-slot": "command-separator", ..props.attributes } }
}
