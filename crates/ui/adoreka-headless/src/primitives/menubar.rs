//! Accessible application menubar primitives (`role="menubar"`, Left/Right menu switching).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    RovingState, aria_bool, data_flag, use_escape_layer, use_outside_dismiss_when,
    use_roving_state, use_unique_id,
};

#[derive(Clone, Copy)]
struct MenubarCtx {
    active_menu: Signal<Option<usize>>,
    roving: RovingState,
}

#[derive(Clone, Copy)]
struct MenuCtx {
    index: usize,
    popup_id: Signal<String>,
    item_roving: RovingState,
}

#[derive(Clone, Copy)]
struct MenuPopupCtx {
    next_item_idx: Signal<usize>,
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

    use_context_provider(|| MenubarCtx { active_menu, roving });
    use_outside_dismiss_when(root_id, is_any_open, move || {
        if active_menu.peek().is_some() {
            active_menu.set(None);
        }
    });
    use_escape_layer(is_any_open, move || active_menu.set(None));

    let rid = root_id.read().clone();
    rsx! {
        div {
            id: "{rid}",
            role: "menubar",
            "data-slot": "menubar",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Menu`].
#[derive(Props, Clone, PartialEq)]
pub struct MenuProps {
    /// Zero-based position inside [`Root`].
    pub index: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Single top-level menu slot inside a [`Root`] menubar.
#[component]
pub fn Menu(props: MenuProps) -> Element {
    let bar = use_context::<MenubarCtx>();
    let popup_id = use_unique_id();
    let item_roving = use_roving_state(0);
    use_context_provider(|| MenuCtx { index: props.index, popup_id, item_roving });

    let is_open = *bar.active_menu.read() == Some(props.index);
    rsx! {
        div {
            "data-slot": "menubar-menu",
            "data-state": if is_open { "open" } else { "closed" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Disables this menu trigger.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label.
    pub children: Element,
}

/// Menubar trigger (`role="menuitem"`, `aria-haspopup="menu"`, `aria-expanded`).
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut bar = use_context::<MenubarCtx>();
    let menu = use_context::<MenuCtx>();
    let is_open = *bar.active_menu.read() == Some(menu.index);
    let is_disabled = (props.disabled)();
    let trigger_id = bar.roving.item_id(menu.index);
    bar.roving.register(menu.index, trigger_id.clone(), is_disabled);
    let tab_index = if bar.roving.is_tab_stop(menu.index) { 0 } else { -1 };
    let pid = menu.popup_id.read().clone();

    rsx! {
        button {
            id: "{trigger_id}",
            r#type: "button",
            role: "menuitem",
            aria_haspopup: "menu",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "menubar-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onmounted: move |evt| bar.roving.register_mounted(menu.index, evt.data()),
            onfocus: move |_| bar.roving.set_focused(menu.index),
            onmouseenter: move |_| {
                let cur = *bar.active_menu.peek();
                if cur.is_some() && cur != Some(menu.index) && !(props.disabled)() {
                    bar.active_menu.set(Some(menu.index));
                }
            },
            onclick: move |_| {
                if !(props.disabled)() {
                    let cur = *bar.active_menu.peek();
                    let next = if cur == Some(menu.index) { None } else { Some(menu.index) };
                    if cur != next {
                        bar.active_menu.set(next);
                    }
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let target = match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => bar.roving.focus_move(menu.index, 1, true),
                    Key::Named(NamedKey::ArrowLeft) => bar.roving.focus_move(menu.index, -1, true),
                    Key::Named(NamedKey::Home) => bar.roving.focus_first(),
                    Key::Named(NamedKey::End) => bar.roving.focus_last(),
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        if *bar.active_menu.peek() != Some(menu.index) {
                            bar.active_menu.set(Some(menu.index));
                        }
                        menu.item_roving.focus_first();
                        return;
                    }
                    _ => return,
                };
                evt.prevent_default();
                let cur = *bar.active_menu.peek();
                if cur.is_some() && cur != Some(target) {
                    bar.active_menu.set(Some(target));
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] entries.
    pub children: Element,
}

#[component]
fn PopupScope(children: Element) -> Element {
    let next_item_idx = use_signal(|| 0usize);
    use_context_provider(|| MenuPopupCtx { next_item_idx });
    rsx! { {children} }
}

/// Popup menu list revealed under the active [`Menu`].
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let bar = use_context::<MenubarCtx>();
    let menu = use_context::<MenuCtx>();
    if *bar.active_menu.read() != Some(menu.index) {
        return rsx! {};
    }
    let pid = menu.popup_id.read().clone();
    rsx! {
        div {
            id: "{pid}",
            role: "menu",
            "data-slot": "menubar-popup",
            "data-state": "open",
            "data-open": data_flag(true),
            ..props.attributes,
            PopupScope { {props.children} }
        }
    }
}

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
        if let Some(mut popup_ctx) = popup {
            let i = *popup_ctx.next_item_idx.peek();
            popup_ctx.next_item_idx.set(i + 1);
            i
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
    use super::*;
    use dioxus_vdom::NoOpMutations;

    #[test]
    fn popup_scope_restarts_item_indices_after_reopen() {
        #[component]
        fn Harness() -> Element {
            let (mut open, mut phase) = (use_signal(|| true), use_signal(|| 0u8));
            let active_menu = use_signal(|| Some(0usize));
            let (roving, popup_id, item_roving) =
                (use_roving_state(0), use_unique_id(), use_roving_state(0));
            use_context_provider(|| MenubarCtx { active_menu, roving });
            use_context_provider(|| MenuCtx { index: 0, popup_id, item_roving });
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
