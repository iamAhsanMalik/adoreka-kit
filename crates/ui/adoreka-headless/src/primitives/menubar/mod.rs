//! Accessible application menubar primitives (`role="menubar"`, Left/Right menu switching).

mod item;
mod menu;

use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    RovingState, merge_attributes, use_escape_layer, use_outside_dismiss_when, use_roving_state,
    use_unique_id,
};

pub use item::{Item, ItemProps};
pub use menu::{Menu, MenuProps, Popup, PopupProps, Trigger, TriggerProps};

#[derive(Clone, Copy)]
pub(super) struct MenubarCtx {
    pub(super) active_menu: Signal<Option<usize>>,
    pub(super) roving: RovingState,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Menu`] containers.
    pub children: Element,
}

/// Top-level horizontal menubar (`role="menubar"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let mut active_menu = use_signal(|| None::<usize>);
    let is_any_open = use_memo(move || active_menu.read().is_some());
    let roving = use_roving_state(0);
    let root_id = use_unique_id();
    use_sync_explicit_id(root_id, &props.attributes);

    use_context_provider(|| MenubarCtx { active_menu, roving });
    use_outside_dismiss_when(root_id, is_any_open, move || {
        if active_menu.peek().is_some() {
            active_menu.set(None);
        }
    });
    use_escape_layer(is_any_open, move || {
        let cur = *active_menu.peek();
        if let Some(idx) = cur {
            active_menu.set(None);
            roving.focus_index(idx);
        }
    });

    let rid = root_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", rid, None, false)], props.attributes]);
    rsx! {
        div {
            role: "menubar",
            "data-slot": "menubar",
            ..merged,
            {props.children}
        }
    }
}
