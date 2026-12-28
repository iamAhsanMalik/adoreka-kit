//! Tree view item, trigger, content group, and indicator subcomponents.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::{TreeCtx, TreeNodeMeta};
use crate::core::{aria_bool, data_flag};

#[derive(Clone)]
struct TreeItemCtx {
    id: String,
}

#[derive(Clone)]
struct TreeParentCtx {
    id: String,
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Unique identifier for this tree node.
    pub id: String,
    /// Nesting depth (`1`-indexed) emitted as `aria-level`.
    #[props(default = 1)]
    pub level: usize,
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
    let parent_id = try_use_context::<TreeParentCtx>().map(|p| p.id);
    let is_expanded = ctx.is_expanded(&props.id);
    let is_selected = ctx.is_selected(&props.id);
    let is_branch = props.expandable.unwrap_or_else(|| is_expanded || ctx.is_branch(&props.id));
    let tab_index = if ctx.is_tab_stop(&props.id) { 0 } else { -1 };
    let dom_id = ctx.dom_id(&props.id);

    let (id_eff, parent_eff, level_eff) = (props.id.clone(), parent_id.clone(), props.level);
    use_effect(use_reactive!(|(id_eff, parent_eff, level_eff)| {
        ctx.register_visible(TreeNodeMeta { id: id_eff, parent_id: parent_eff, level: level_eff });
    }));
    let id_drop = props.id.clone();
    use_drop(move || ctx.unregister_visible(&id_drop));

    use_context_provider(|| TreeItemCtx { id: props.id.clone() });
    let (id_mount, id_focus, id_click, id_key) =
        (props.id.clone(), props.id.clone(), props.id.clone(), props.id.clone());

    rsx! {
        div {
            id: "{dom_id}",
            role: "treeitem",
            tabindex: "{tab_index}",
            aria_level: "{props.level}",
            aria_expanded: is_branch.then_some(aria_bool(is_expanded)),
            aria_selected: aria_bool(is_selected),
            "data-slot": "tree-view-item",
            "data-state": if is_expanded { "open" } else { "closed" },
            "data-selected": data_flag(is_selected),
            onmounted: move |evt| ctx.register_mounted(id_mount.clone(), evt.data()),
            onfocus: move |evt| {
                evt.stop_propagation();
                ctx.set_focused(&id_focus);
            },
            onclick: move |evt| {
                evt.stop_propagation();
                ctx.focus_node(&id_click);
                ctx.select_node(&id_click);
                if is_branch {
                    ctx.toggle_branch(&id_click);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                handle_tree_keydown(&evt, &ctx, &id_key, parent_id.as_deref(), is_branch);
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
                ctx.focus_neighbor(id, 1);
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
    let id_reg = item.id.clone();
    let id_drop = item.id.clone();
    use_effect(use_reactive!(|(id_reg,)| {
        if !ctx.branch_ids.peek().contains(&id_reg) {
            ctx.branch_ids.write().insert(id_reg);
        }
    }));
    use_drop(move || {
        if let Ok(mut set) = ctx.branch_ids.try_write() {
            set.remove(&id_drop);
        }
    });
    use_context_provider(|| TreeParentCtx { id: item.id.clone() });

    if !ctx.is_expanded(&item.id) {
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
    let is_expanded = ctx.is_expanded(&item.id);
    let is_selected = ctx.is_selected(&item.id);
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
