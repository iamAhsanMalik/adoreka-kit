//! Accessible hierarchical tree view primitives (`role="tree"`, `role="treeitem"`).

mod item;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use dioxus::prelude::*;

use crate::core::{dom, use_controlled, use_unique_id};

pub use item::{
    Content, ContentProps, Indicator, IndicatorProps, Item, ItemProps, Trigger, TriggerProps,
};

#[derive(Clone, PartialEq, Eq)]
pub(super) struct TreeNodeMeta {
    pub(super) id: String,
    pub(super) parent_id: Option<String>,
    pub(super) level: usize,
}

#[derive(Clone, Copy)]
pub(super) struct TreeCtx {
    pub(super) base_id: Signal<String>,
    pub(super) expanded: Memo<HashSet<String>>,
    pub(super) set_expanded: Callback<HashSet<String>>,
    pub(super) controlled_selected: ReadSignal<Option<String>>,
    pub(super) internal_selected: Signal<Option<String>>,
    pub(super) on_select: Signal<Callback<String>>,
    pub(super) focused_id: Signal<Option<String>>,
    pub(super) visible_nodes: Signal<Vec<TreeNodeMeta>>,
    pub(super) branch_ids: Signal<HashSet<String>>,
    pub(super) mounted: CopyValue<HashMap<String, Rc<MountedData>>>,
}

impl TreeCtx {
    pub(super) fn dom_id(self, id: &str) -> String {
        format!("{}-node-{id}", self.base_id.read())
    }

    pub(super) fn is_expanded(self, id: &str) -> bool {
        self.expanded.read().contains(id)
    }

    pub(super) fn is_selected(self, id: &str) -> bool {
        let ext = self.controlled_selected.cloned();
        if ext.is_some() {
            return ext.as_deref() == Some(id);
        }
        self.internal_selected.read().as_deref() == Some(id)
    }

    pub(super) fn is_branch(self, id: &str) -> bool {
        self.branch_ids.read().contains(id)
    }

    pub(super) fn is_tab_stop(self, id: &str) -> bool {
        let nodes = self.visible_nodes.read();
        let focused = self.focused_id.read();
        if let Some(fid) = focused.as_deref()
            && nodes.iter().any(|n| n.id == fid)
        {
            return fid == id;
        }
        nodes.first().is_some_and(|first| first.id == id)
    }

    pub(super) fn select_node(mut self, id: &str) {
        if self.controlled_selected.peek().is_none() {
            self.internal_selected.set(Some(id.to_owned()));
        }
        self.on_select.peek().call(id.to_owned());
    }

    pub(super) fn set_branch_expanded(self, id: &str, open: bool) {
        let mut next = self.expanded.peek().clone();
        let changed = if open { next.insert(id.to_owned()) } else { next.remove(id) };
        if changed {
            self.set_expanded.call(next);
        }
    }

    pub(super) fn toggle_branch(self, id: &str) {
        let is_open = self.expanded.peek().contains(id);
        self.set_branch_expanded(id, !is_open);
    }

    pub(super) fn register_visible(mut self, node: TreeNodeMeta) {
        if self.visible_nodes.peek().iter().any(|n| n == &node) {
            return;
        }
        let mut nodes = self.visible_nodes.write();
        if let Some(pos) = nodes.iter().position(|n| n.id == node.id) {
            if let Some(existing) = nodes.get_mut(pos) {
                *existing = node;
            }
            return;
        }
        let insert_at = find_subtree_insert_pos(&nodes, node.parent_id.as_deref());
        nodes.insert(insert_at, node);
    }

    pub(super) fn unregister_visible(mut self, id: &str) {
        if let Ok(mut nodes) = self.visible_nodes.try_write() {
            nodes.retain(|n| n.id != id);
        }
        if let Ok(mut map) = self.mounted.try_write() {
            map.remove(id);
        }
    }

    pub(super) fn register_mounted(mut self, id: String, data: Rc<MountedData>) {
        if let Ok(mut map) = self.mounted.try_write() {
            map.insert(id, data);
        }
    }

    pub(super) fn set_focused(mut self, id: &str) {
        if self.focused_id.peek().as_deref() != Some(id) {
            self.focused_id.set(Some(id.to_owned()));
        }
    }

    pub(super) fn focus_node(self, id: &str) {
        self.set_focused(id);
        let mounted = self.mounted.try_peek().ok().and_then(|m| m.get(id).cloned());
        let fallback = format!("{}-node-{id}", self.base_id.peek());
        dom::focus_mounted(mounted, &fallback);
    }

    pub(super) fn focus_neighbor(self, current: &str, delta: isize) {
        let target = {
            let nodes = self.visible_nodes.peek();
            let Some(pos) = nodes.iter().position(|n| n.id == current) else { return };
            let next_pos = if delta > 0 {
                pos.saturating_add(1).min(nodes.len().saturating_sub(1))
            } else {
                pos.saturating_sub(1)
            };
            nodes.get(next_pos).map(|n| n.id.clone())
        };
        if let Some(id) = target {
            self.focus_node(&id);
        }
    }

    pub(super) fn focus_first_child(self, parent_id: &str) {
        let target = {
            let nodes = self.visible_nodes.peek();
            nodes.iter().find(|n| n.parent_id.as_deref() == Some(parent_id)).map(|n| n.id.clone())
        };
        if let Some(id) = target {
            self.focus_node(&id);
        }
    }

    pub(super) fn focus_edge(self, first: bool) {
        let target = {
            let nodes = self.visible_nodes.peek();
            let node = if first { nodes.first() } else { nodes.last() };
            node.map(|n| n.id.clone())
        };
        if let Some(id) = target {
            self.focus_node(&id);
        }
    }
}

fn find_subtree_insert_pos(nodes: &[TreeNodeMeta], parent_id: Option<&str>) -> usize {
    let Some(pid) = parent_id else {
        return nodes.len();
    };
    let Some(parent_pos) = nodes.iter().position(|n| n.id == pid) else {
        return nodes.len();
    };
    let parent_level = nodes.get(parent_pos).map_or(0, |n| n.level);
    let mut cursor = parent_pos.saturating_add(1);
    while let Some(candidate) = nodes.get(cursor) {
        if candidate.level <= parent_level {
            break;
        }
        cursor = cursor.saturating_add(1);
    }
    cursor
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled set of expanded node IDs.
    pub expanded: ReadSignal<Option<HashSet<String>>>,
    /// Initial expanded node IDs when uncontrolled.
    #[props(default)]
    pub default_expanded: HashSet<String>,
    /// Callback invoked when the expanded node set changes.
    #[props(default)]
    pub on_expanded_change: Callback<HashSet<String>>,
    /// Controlled selected node ID.
    pub selected: ReadSignal<Option<String>>,
    /// Initial selected node ID when uncontrolled.
    #[props(default)]
    pub default_selected: Option<String>,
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
    let (expanded, set_expanded) =
        use_controlled(props.expanded, props.default_expanded, props.on_expanded_change);
    let internal_selected = use_signal(|| props.default_selected);
    let on_select_prop = props.on_select;
    let mut on_select = use_signal(|| on_select_prop);
    use_effect(use_reactive!(|(on_select_prop,)| {
        on_select.set(on_select_prop);
    }));
    let focused_id = use_signal(|| None::<String>);
    let visible_nodes = use_signal(Vec::new);
    let branch_ids = use_signal(HashSet::new);
    let mounted = use_hook(|| CopyValue::new(HashMap::new()));
    use_context_provider(|| TreeCtx {
        base_id,
        expanded,
        set_expanded,
        controlled_selected: props.selected,
        internal_selected,
        on_select,
        focused_id,
        visible_nodes,
        branch_ids,
        mounted,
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
