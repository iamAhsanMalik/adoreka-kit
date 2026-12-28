//! Menubar [`Item`] component and popup-scope index reset tests.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::MenubarCtx;
use super::menu::{MenuCtx, MenuPopupCtx};
use crate::core::aria_bool;

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Optional explicit zero-based index for roving keyboard navigation.
    #[props(default)]
    pub index: Option<usize>,
    /// Disables this item.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Activation callback.
    #[props(default)]
    pub on_select: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label.
    pub children: Element,
}

/// Activatable menubar item (`role="menuitem"`) with roving arrow-key navigation.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut bar = use_context::<MenubarCtx>();
    let menu = use_context::<MenuCtx>();
    let popup = try_use_context::<MenuPopupCtx>();
    let auto_idx = use_hook(|| {
        if let Some(popup_ctx) = popup {
            popup_ctx.next_item_idx.try_peek().ok().map_or(0, |c| {
                let i = c.get();
                c.set(i + 1);
                i
            })
        } else {
            0
        }
    });
    let idx = props.index.unwrap_or(auto_idx);
    let is_disabled = (props.disabled)();
    let item_id = menu.item_roving.item_id(idx);
    menu.item_roving.register(idx, item_id.clone(), is_disabled);
    let tab_index = if menu.item_roving.is_tab_stop(idx) { 0 } else { -1 };
    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "menuitem",
            disabled: is_disabled,
            aria_disabled: is_disabled.then_some("true"),
            tabindex: "{tab_index}",
            "data-slot": "menubar-item",
            "data-disabled": aria_bool(is_disabled),
            onmounted: move |evt| menu.item_roving.register_mounted(idx, evt.data()),
            onfocus: move |_| menu.item_roving.set_focused(idx),
            onclick: move |_| {
                if !(props.disabled)() {
                    props.on_select.call(());
                    if bar.active_menu.peek().is_some() {
                        bar.active_menu.set(None);
                    }
                }
            },
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::ArrowDown) => {
                    evt.prevent_default();
                    menu.item_roving.focus_move(idx, 1, true);
                }
                Key::Named(NamedKey::ArrowUp) => {
                    evt.prevent_default();
                    menu.item_roving.focus_move(idx, -1, true);
                }
                Key::Named(NamedKey::ArrowRight) => {
                    evt.prevent_default();
                    let next_menu = bar.roving.focus_move(*menu.index.peek(), 1, true);
                    bar.active_menu.set(Some(next_menu));
                }
                Key::Named(NamedKey::ArrowLeft) => {
                    evt.prevent_default();
                    let next_menu = bar.roving.focus_move(*menu.index.peek(), -1, true);
                    bar.active_menu.set(Some(next_menu));
                }
                Key::Named(NamedKey::Home) => {
                    evt.prevent_default();
                    menu.item_roving.focus_first();
                }
                Key::Named(NamedKey::End) => {
                    evt.prevent_default();
                    menu.item_roving.focus_last();
                }
                Key::Named(NamedKey::Tab) if bar.active_menu.peek().is_some() => {
                    bar.active_menu.set(None);
                }
                _ => {}
            },
            ..props.attributes,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::menu::PopupScope;
    use super::*;
    use crate::core::{use_roving_state, use_unique_id};
    use dioxus_vdom::NoOpMutations;

    #[test]
    fn popup_scope_restarts_item_indices_after_reopen() {
        #[component]
        fn Harness() -> Element {
            let (mut open, mut phase) = (use_signal(|| true), use_signal(|| 0u8));
            let active_menu = use_signal(|| Some(0usize));
            let (roving, popup_id, item_roving) =
                (use_roving_state(0), use_unique_id(), use_roving_state(0));
            let index = use_signal(|| 0usize);
            let pending_focus_first = use_signal(|| false);
            let pending_focus_last = use_signal(|| false);
            use_context_provider(|| MenubarCtx { active_menu, roving });
            use_context_provider(|| MenuCtx {
                index,
                popup_id,
                item_roving,
                pending_focus_first,
                pending_focus_last,
            });
            use_effect(move || {
                let cur = *phase.read();
                match cur {
                    0 => {
                        phase.set(1);
                        open.set(false);
                    }
                    1 => {
                        phase.set(2);
                        open.set(true);
                    }
                    _ => {}
                }
            });
            if !*open.read() {
                return rsx! {};
            }
            rsx! { PopupScope { Item { "First" } Item { "Second" } } }
        }
        let mut dom = VirtualDom::new(Harness);
        dom.rebuild_in_place();
        for _ in 0..4 {
            dom.render_immediate(&mut NoOpMutations);
        }
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("-item-0\"") && html.contains("-item-1\""), "bad ids: {html}");
        assert!(!html.contains("-item-2\""), "auto_idx leaked across reopen: {html}");
    }
}
