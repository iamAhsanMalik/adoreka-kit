//! Dropdown menu [`Item`] component with arrow-key roving focus.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::DropdownMenuCtx;
use crate::core::aria_bool;

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps<T: Clone + PartialEq + 'static> {
    /// Zero-based index for roving keyboard navigation.
    pub index: usize,
    /// Value emitted via `on_select` when activated.
    pub value: T,
    /// Disables this menu item.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked with `value` when activated.
    #[props(default)]
    pub on_select: Callback<T>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label content.
    pub children: Element,
}

/// Activatable menu item exposing `role="menuitem"` and arrow-key roving focus.
#[component]
pub fn Item<T: Clone + PartialEq + 'static>(props: ItemProps<T>) -> Element {
    let ctx = use_context::<DropdownMenuCtx>();
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let item_id = ctx.roving.item_id(props.index);
    ctx.roving.register(props.index, item_id.clone(), is_disabled);
    let tab_index = if ctx.roving.is_tab_stop(props.index) { 0 } else { -1 };
    let val = props.value.clone();

    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "menuitem",
            disabled: is_disabled,
            aria_disabled: is_disabled.then_some("true"),
            tabindex: "{tab_index}",
            "data-slot": "dropdown-menu-item",
            "data-disabled": aria_bool(is_disabled),
            onmounted: move |evt| ctx.roving.register_mounted(props.index, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(props.index),
            onclick: move |_| {
                if !((ctx.disabled)() || (props.disabled)()) {
                    props.on_select.call(val.clone());
                    ctx.close_and_restore_focus();
                }
            },
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::ArrowDown) => {
                    evt.prevent_default();
                    ctx.roving.focus_move(props.index, 1, *ctx.roving_loop.peek());
                }
                Key::Named(NamedKey::ArrowUp) => {
                    evt.prevent_default();
                    ctx.roving.focus_move(props.index, -1, *ctx.roving_loop.peek());
                }
                Key::Named(NamedKey::Home) => {
                    evt.prevent_default();
                    ctx.roving.focus_first();
                }
                Key::Named(NamedKey::End) => {
                    evt.prevent_default();
                    ctx.roving.focus_last();
                }
                Key::Named(NamedKey::Tab) => ctx.set_open.call(false),
                _ => {}
            },
            ..props.attributes,
            {props.children}
        }
    }
}
