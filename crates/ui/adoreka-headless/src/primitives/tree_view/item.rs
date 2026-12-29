//! Tree view item, trigger, content group, and indicator subcomponents.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::{TreeCtx, TreeNodeMeta};
use crate::core::{aria_bool, data_flag};

#[derive(Clone, Copy)]
struct TreeItemCtx {
    id: Signal<String>,
    level: Signal<usize>,
}

#[derive(Clone, Copy)]
struct TreeParentCtx {
    id: Signal<String>,
    level: Signal<usize>,
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Unique identifier for this tree node.
    pub id: String,
    /// Optional nesting depth (`1`-indexed) emitted as `aria-level`.
    ///
    /// When omitted, automatically derives `parent_level + 1` from the enclosing [`Content`]
    /// group, defaulting to `1` for root nodes.
    #[props(default)]
    pub level: Option<usize>,
    /// Optional explicit override for whether this node is an expandable branch.
    ///
    /// When omitted, `aria-expanded` is emitted only if this item has a [`Content`] child
    /// or is currently present in the expanded set.
    #[props(default)]
    pub expandable: Option<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and optional [`Content`].
    pub children: Element,
}

/// Tree node container (`role="treeitem"`, roving `tabindex`, optional `aria-expanded`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx = use_context::<TreeCtx>();
    let parent_ctx = try_use_context::<TreeParentCtx>();
    let derived_level = props.level.map_or_else(
        || parent_ctx.map_or(1, |p| (*p.level.read()).saturating_add(1)),
        |l| l.max(1),
    );
    let id_prop = props.id;
    let id_eff = id_prop.clone();
    let mut id_sig = use_signal(|| id_prop.clone());
    let mut level_sig = use_signal(|| derived_level);
    use_effect(use_reactive!(|(id_eff, derived_level)| {
        let prev_id = id_sig.peek().clone();
        if prev_id != id_eff {
            ctx.unregister_visible(&prev_id);
            id_sig.set(id_eff.clone());
        }
        if *level_sig.peek() != derived_level {
            level_sig.set(derived_level);
        }
    }));
    use_effect(move || {
        let cur_id = id_sig.read().clone();
        let cur_level = *level_sig.read();
        let cur_parent = parent_ctx.map(|p| p.id.read().clone());
        ctx.register_visible(TreeNodeMeta { id: cur_id, parent_id: cur_parent, level: cur_level });
    });
    use_drop(move || {
        if let Ok(cur_id) = id_sig.try_peek() {
            ctx.unregister_visible(&cur_id);
        }
    });

    let is_expanded = ctx.is_expanded(&id_prop);
    let is_selected = ctx.is_selected(&id_prop);
    let is_branch = props.expandable.unwrap_or_else(|| is_expanded || ctx.is_branch(&id_prop));
    let tab_index = if ctx.is_tab_stop(&id_prop) { 0 } else { -1 };
    let dom_id = ctx.dom_id(&id_prop);
    use_context_provider(|| TreeItemCtx { id: id_sig, level: level_sig });

    rsx! {
        div {
            id: "{dom_id}",
            role: "treeitem",
            tabindex: "{tab_index}",
            aria_level: "{derived_level}",
            aria_expanded: is_branch.then_some(aria_bool(is_expanded)),
            aria_selected: aria_bool(is_selected),
            "data-slot": "tree-view-item",
            "data-state": if is_expanded { "open" } else { "closed" },
            "data-selected": data_flag(is_selected),
            onmounted: move |evt| ctx.register_mounted(id_sig.peek().clone(), evt.data()),
            onfocus: move |evt| {
                evt.stop_propagation();
                ctx.set_focused(&id_sig.peek());
            },
            onclick: move |evt| {
                evt.stop_propagation();
                let cur_id = id_sig.peek().clone();
                ctx.focus_node(&cur_id);
                ctx.select_node(&cur_id);
                if is_branch {
                    ctx.toggle_branch(&cur_id);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let cur_id = id_sig.peek().clone();
                let pid = parent_ctx.map(|p| p.id.peek().clone());
                handle_tree_keydown(&evt, &ctx, &cur_id, pid.as_deref(), is_branch);
            },
            ..props.attributes,
            {props.children}
        }
    }
}

fn handle_tree_keydown(
    evt: &KeyboardEvent,
    ctx: &TreeCtx,
    id: &str,
    parent_id: Option<&str>,
    is_branch: bool,
) {
    match evt.key() {
        Key::Named(NamedKey::ArrowRight) => {
            evt.prevent_default();
            evt.stop_propagation();
            if is_branch && !ctx.expanded.peek().contains(id) {
                ctx.set_branch_expanded(id, true);
            } else if is_branch {
                ctx.focus_first_child(id);
            }
        }
        Key::Named(NamedKey::ArrowLeft) => {
            evt.prevent_default();
            evt.stop_propagation();
            if is_branch && ctx.expanded.peek().contains(id) {
                ctx.set_branch_expanded(id, false);
            } else if let Some(pid) = parent_id {
                ctx.focus_node(pid);
            }
        }
        Key::Named(NamedKey::ArrowDown) => {
            evt.prevent_default();
            evt.stop_propagation();
            ctx.focus_neighbor(id, 1);
        }
        Key::Named(NamedKey::ArrowUp) => {
            evt.prevent_default();
            evt.stop_propagation();
            ctx.focus_neighbor(id, -1);
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            evt.stop_propagation();
            ctx.focus_edge(true);
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            evt.stop_propagation();
            ctx.focus_edge(false);
        }
        Key::Named(NamedKey::Enter) => {
            evt.prevent_default();
            evt.stop_propagation();
            ctx.select_node(id);
            if is_branch {
                ctx.toggle_branch(id);
            }
        }
        Key::Character(ref s) if s == " " => {
            evt.prevent_default();
            evt.stop_propagation();
            ctx.select_node(id);
            if is_branch {
                ctx.toggle_branch(id);
            }
        }
        _ => {}
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Node label and optional [`Indicator`].
    pub children: Element,
}

/// Label wrapper rendered inside the focusable [`Item`] (`role="treeitem"`).
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    rsx! {
        span {
            "data-slot": "tree-view-trigger",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Nested [`Item`] children.
    pub children: Element,
}

/// Collapsible child group (`role="group"`) rendered when parent [`Item`] is expanded.
#[component]
pub fn Content(props: ContentProps) -> Element {
    let mut ctx = use_context::<TreeCtx>();
    let item = use_context::<TreeItemCtx>();
    let mut last_id = use_signal(|| None::<String>);
    use_effect(move || {
        let cur_id = item.id.read().clone();
        let prev = last_id.peek().clone();
        if prev.as_deref() != Some(cur_id.as_str()) {
            let mut set = ctx.branch_ids.write();
            if let Some(old) = prev {
                set.remove(&old);
            }
            set.insert(cur_id.clone());
            drop(set);
            last_id.set(Some(cur_id));
        }
    });
    use_drop(move || {
        if let Ok(prev) = last_id.try_peek()
            && let Some(old) = prev.as_deref()
            && let Ok(mut set) = ctx.branch_ids.try_write()
        {
            set.remove(old);
        }
    });
    use_context_provider(|| TreeParentCtx { id: item.id, level: item.level });

    let cur_id = item.id.read().clone();
    if !ctx.is_expanded(&cur_id) {
        return rsx! {};
    }
    rsx! {
        div {
            role: "group",
            "data-slot": "tree-view-content",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Chevron or icon content.
    #[props(default)]
    pub children: Element,
}

/// Decorative expand/collapse chevron reflecting the parent node state.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<TreeCtx>();
    let item = use_context::<TreeItemCtx>();
    let cur_id = item.id.read().clone();
    let is_expanded = ctx.is_expanded(&cur_id);
    let is_selected = ctx.is_selected(&cur_id);
    rsx! {
        span {
            aria_hidden: "true",
            "data-slot": "tree-view-indicator",
            "data-state": if is_expanded { "open" } else { "closed" },
            "data-selected": data_flag(is_selected),
            ..props.attributes,
            {props.children}
        }
    }
}
