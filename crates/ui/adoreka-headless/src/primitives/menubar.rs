//! Accessible application menubar primitives (`role="menubar"`, Left/Right menu switching).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    aria_bool, data_flag, roving_next_index, use_global_escape_listener, use_outside_dismiss,
    use_unique_id,
};

#[derive(Clone, Copy)]
struct MenubarCtx {
    active_menu: Signal<Option<usize>>,
    focused_menu: Signal<usize>,
    menu_count: Signal<usize>,
}

#[derive(Clone, Copy)]
struct MenuCtx {
    index: usize,
    popup_id: Signal<String>,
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
    let focused_menu = use_signal(|| 0usize);
    let menu_count = use_signal(|| 0usize);
    let root_id = use_unique_id();

    use_context_provider(|| MenubarCtx { active_menu, focused_menu, menu_count });
    use_outside_dismiss(root_id, move || active_menu.set(None));
    use_global_escape_listener(move || active_menu.set(None));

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
    let mut bar = use_context::<MenubarCtx>();
    let popup_id = use_unique_id();
    use_hook(move || {
        let next = (*bar.menu_count.peek()).max(props.index + 1);
        bar.menu_count.set(next);
    });
    use_context_provider(|| MenuCtx { index: props.index, popup_id });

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
    let tab_index = if *bar.focused_menu.read() == menu.index { 0 } else { -1 };
    let pid = menu.popup_id.read().clone();

    rsx! {
        button {
            r#type: "button",
            role: "menuitem",
            aria_haspopup: "menu",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "menubar-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onfocus: move |_| bar.focused_menu.set(menu.index),
            onmouseenter: move |_| {
                if bar.active_menu.read().is_some() && !is_disabled {
                    bar.active_menu.set(Some(menu.index));
                }
            },
            onclick: move |_| {
                if !is_disabled {
                    let next = if is_open { None } else { Some(menu.index) };
                    bar.active_menu.set(next);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let count = *bar.menu_count.read();
                let next = match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => {
                        Some(roving_next_index(menu.index, count, 1, true))
                    }
                    Key::Named(NamedKey::ArrowLeft) => {
                        Some(roving_next_index(menu.index, count, -1, true))
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        bar.active_menu.set(Some(menu.index));
                        None
                    }
                    _ => None,
                };
                if let Some(target) = next {
                    evt.prevent_default();
                    bar.focused_menu.set(target);
                    if bar.active_menu.read().is_some() {
                        bar.active_menu.set(Some(target));
                    }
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
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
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

/// Activatable menubar item (`role="menuitem"`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut bar = use_context::<MenubarCtx>();
    let is_disabled = (props.disabled)();
    rsx! {
        button {
            r#type: "button",
            role: "menuitem",
            disabled: is_disabled,
            "data-slot": "menubar-item",
            "data-disabled": data_flag(is_disabled),
            onclick: move |_| {
                if !is_disabled {
                    props.on_select.call(());
                    bar.active_menu.set(None);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
