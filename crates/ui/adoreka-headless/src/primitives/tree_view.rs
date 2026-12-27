//! Accessible hierarchical tree view primitives (`role="tree"`, `role="treeitem"`).

use std::collections::HashSet;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::{aria_bool, data_flag, dom, use_unique_id};

#[derive(Clone, Copy)]
struct TreeCtx {
    base_id: Signal<String>,
    expanded: Signal<HashSet<String>>,
    selected: Signal<Option<String>>,
    visible_ids: Signal<Vec<String>>,
    on_select: Callback<String>,
}

#[derive(Clone)]
struct TreeItemCtx {
    id: String,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Initial expanded node IDs.
    #[props(default)]
    pub default_expanded: HashSet<String>,
    /// Accessible tree label.
    #[props(default = "Tree".to_string())]
    pub aria_label: String,
    /// Callback invoked when a node is selected.
    #[props(default)]
    pub on_select: Callback<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Root [`Item`] nodes.
    pub children: Element,
}

/// Top-level tree container (`role="tree"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let base_id = use_unique_id();
    let expanded = use_signal(|| props.default_expanded);
    let selected = use_signal(|| None::<String>);
    let visible_ids = use_signal(Vec::new);
    use_context_provider(|| TreeCtx {
        base_id,
        expanded,
        selected,
        visible_ids,
        on_select: props.on_select,
    });
    rsx! {
        div {
            role: "tree",
            aria_label: "{props.aria_label}",
            "data-slot": "tree-view",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Unique identifier for this tree node.
    pub id: String,
    /// Nesting depth (`1`-indexed) emitted as `aria-level`.
    #[props(default = 1)]
    pub level: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and optional [`Content`].
    pub children: Element,
}

/// Tree node container (`role="treeitem"`, `aria-expanded`, `aria-selected`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx = use_context::<TreeCtx>();
    let is_expanded = ctx.expanded.read().contains(&props.id);
    let is_selected = ctx.selected.read().as_deref() == Some(props.id.as_str());
    use_context_provider(|| TreeItemCtx { id: props.id.clone() });

    rsx! {
        div {
            role: "treeitem",
            aria_level: "{props.level}",
            aria_expanded: aria_bool(is_expanded),
            aria_selected: aria_bool(is_selected),
            "data-slot": "tree-view-item",
            "data-state": if is_expanded { "open" } else { "closed" },
            "data-selected": data_flag(is_selected),
            ..props.attributes,
            {props.children}
        }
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

/// Native button toggling expansion and selecting the enclosing [`Item`].
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<TreeCtx>();
    let item = use_context::<TreeItemCtx>();
    let id_reg = item.id.clone();
    let id_drop = item.id.clone();
    let id_click = item.id.clone();
    let id_key = item.id.clone();
    let base = ctx.base_id.read().clone();
    let btn_id = format!("{base}-node-{}", item.id);

    use_effect(move || {
        if !ctx.visible_ids.peek().iter().any(|v| v == &id_reg) {
            ctx.visible_ids.write().push(id_reg.clone());
        }
    });
    use_drop(move || {
        ctx.visible_ids.write().retain(|v| v != &id_drop);
    });

    rsx! {
        button {
            id: "{btn_id}",
            r#type: "button",
            "data-slot": "tree-view-trigger",
            onclick: move |_| {
                ctx.selected.set(Some(id_click.clone()));
                ctx.on_select.call(id_click.clone());
                let mut set = ctx.expanded.write();
                if !set.remove(&id_click) {
                    set.insert(id_click.clone());
                }
            },
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::ArrowRight) => {
                    evt.prevent_default();
                    ctx.expanded.write().insert(id_key.clone());
                }
                Key::Named(NamedKey::ArrowLeft) => {
                    evt.prevent_default();
                    ctx.expanded.write().remove(&id_key);
                }
                Key::Named(NamedKey::ArrowDown) => {
                    evt.prevent_default();
                    focus_neighbor(ctx, &id_key, 1);
                }
                Key::Named(NamedKey::ArrowUp) => {
                    evt.prevent_default();
                    focus_neighbor(ctx, &id_key, -1);
                }
                Key::Named(NamedKey::Home) => {
                    evt.prevent_default();
                    if let Some(first) = ctx.visible_ids.peek().first() {
                        dom::focus_element_by_id(&format!("{}-node-{first}", ctx.base_id.peek()));
                    }
                }
                Key::Named(NamedKey::End) => {
                    evt.prevent_default();
                    if let Some(last) = ctx.visible_ids.peek().last() {
                        dom::focus_element_by_id(&format!("{}-node-{last}", ctx.base_id.peek()));
                    }
                }
                _ => {}
            },
            ..props.attributes,
            {props.children}
        }
    }
}

fn focus_neighbor(ctx: TreeCtx, current: &str, delta: isize) {
    let ids = ctx.visible_ids.peek();
    let Some(pos) = ids.iter().position(|id| id == current) else { return };
    let target =
        if delta > 0 { (pos + 1).min(ids.len().saturating_sub(1)) } else { pos.saturating_sub(1) };
    if let Some(id) = ids.get(target) {
        dom::focus_element_by_id(&format!("{}-node-{id}", ctx.base_id.peek()));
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
    let ctx = use_context::<TreeCtx>();
    let item = use_context::<TreeItemCtx>();
    if !ctx.expanded.read().contains(&item.id) {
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
    let is_expanded = ctx.expanded.read().contains(&item.id);
    let is_selected = ctx.selected.read().as_deref() == Some(item.id.as_str());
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
