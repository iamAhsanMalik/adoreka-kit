//! Popup panel and navigation link/button items for `navbar` primitives.

use std::cell::Cell;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::{NavCtx, NavbarCtx};
use crate::core::{aria_bool, data_flag, use_animated_open};

#[derive(Clone, Copy)]
struct PopupScopeCtx {
    next_item_idx: CopyValue<Cell<usize>>,
}

#[component]
fn PopupScope(children: Element) -> Element {
    let next_item_idx = use_hook(|| CopyValue::new(Cell::new(0usize)));
    use_context_provider(|| PopupScopeCtx { next_item_idx });
    rsx! { {children} }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Navigation links or [`Item`] entries.
    pub children: Element,
}

/// Dropdown panel belonging to an active [`super::Nav`] group.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    #[cfg(not(target_arch = "wasm32"))]
    let mut bar = use_context::<NavbarCtx>();
    #[cfg(target_arch = "wasm32")]
    let bar = use_context::<NavbarCtx>();
    let mut nav = use_context::<NavCtx>();
    let is_open_memo = use_memo(move || *bar.active_nav.read() == Some(*nav.index.read()));
    let anim = use_animated_open(is_open_memo);
    use_effect(move || {
        if !is_open_memo() {
            if *nav.pending_focus_first.peek() {
                nav.pending_focus_first.set(false);
            }
            return;
        }
        if *nav.pending_focus_first.read() && nav.item_roving.has_enabled_item() {
            nav.pending_focus_first.set(false);
            nav.item_roving.focus_first();
        }
    });
    if !anim.render() {
        return rsx! {};
    }
    let is_open = is_open_memo();
    let pid = nav.popup_id.read().clone();
    rsx! {
        div {
            id: "{pid}",
            "data-slot": "navbar-popup",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            onmounted: move |evt| anim.onmounted(evt.data()),
            onkeydown: move |evt: KeyboardEvent| {
                #[cfg(not(target_arch = "wasm32"))]
                if matches!(evt.key(), Key::Named(NamedKey::Escape)) {
                    evt.prevent_default();
                    evt.stop_propagation();
                    bar.cancel_timers();
                    let cur_idx = *nav.index.peek();
                    if bar.active_nav.peek().is_some() {
                        bar.active_nav.set(None);
                    }
                    bar.roving.focus_index(cur_idx);
                }
                #[cfg(target_arch = "wasm32")]
                let _ = (evt, bar, nav);
            },
            ..props.attributes,
            PopupScope { {props.children} }
        }
    }
}

fn handle_item_keydown(
    #[cfg(not(target_arch = "wasm32"))] bar: &NavbarCtx,
    #[cfg(target_arch = "wasm32")] _bar: &NavbarCtx,
    nav: Option<&NavCtx>,
    idx: usize,
    evt: &KeyboardEvent,
) {
    let Some(nav) = nav else {
        return;
    };
    match evt.key() {
        Key::Named(NamedKey::ArrowDown) => {
            evt.prevent_default();
            nav.item_roving.focus_move(idx, 1, true);
        }
        Key::Named(NamedKey::ArrowUp) => {
            evt.prevent_default();
            nav.item_roving.focus_move(idx, -1, true);
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            nav.item_roving.focus_first();
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            nav.item_roving.focus_last();
        }
        #[cfg(not(target_arch = "wasm32"))]
        Key::Named(NamedKey::Escape) => {
            evt.prevent_default();
            evt.stop_propagation();
            let mut bar = *bar;
            bar.cancel_timers();
            let cur_idx = *nav.index.peek();
            if bar.active_nav.peek().is_some() {
                bar.active_nav.set(None);
            }
            bar.roving.focus_index(cur_idx);
        }
        _ => {}
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Optional href; when provided renders `<a>`, otherwise renders `<button>`.
    #[props(default)]
    pub href: Option<String>,
    /// Marks the active route (`aria-current="page"`).
    #[props(default = false)]
    pub current: bool,
    /// Disables link or button mode items.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Optional activation callback.
    #[props(default)]
    pub on_select: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Link or button label.
    pub children: Element,
}

/// Navigation link (`<a>`) or action button (`<button>`) closing any open popup on select.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut bar = use_context::<NavbarCtx>();
    let nav = try_use_context::<NavCtx>();
    let scope = try_use_context::<PopupScopeCtx>();
    let idx = use_hook(|| {
        if let Some(s) = scope {
            s.next_item_idx.try_peek().ok().map_or(0, |c| {
                let i = c.get();
                c.set(i + 1);
                i
            })
        } else {
            0
        }
    });
    let is_disabled = (props.disabled)();
    let item_id = nav.map(|n| {
        let id = n.item_roving.item_id(idx);
        n.item_roving.register(idx, id.clone(), is_disabled);
        id
    });
    if let Some(href) = props.href {
        let safe_href = (!is_disabled).then_some(href);
        rsx! {
            a {
                id: item_id,
                href: safe_href,
                aria_current: props.current.then_some("page"),
                aria_disabled: is_disabled.then_some("true"),
                tabindex: is_disabled.then_some("-1"),
                "data-slot": "navbar-item",
                "data-disabled": aria_bool(is_disabled),
                onmounted: move |evt| {
                    if let Some(n) = nav {
                        n.item_roving.register_mounted(idx, evt.data());
                    }
                },
                onfocus: move |_| {
                    if let Some(n) = nav {
                        n.item_roving.set_focused(idx);
                    }
                },
                onclick: move |evt: MouseEvent| {
                    if (props.disabled)() {
                        evt.prevent_default();
                        return;
                    }
                    bar.cancel_timers();
                    props.on_select.call(());
                    bar.active_nav.set(None);
                },
                onkeydown: move |evt: KeyboardEvent| handle_item_keydown(&bar, nav.as_ref(), idx, &evt),
                ..props.attributes,
                {props.children}
            }
        }
    } else {
        rsx! {
            button {
                id: item_id,
                r#type: "button",
                disabled: is_disabled,
                aria_disabled: is_disabled.then_some("true"),
                "data-slot": "navbar-item",
                "data-disabled": aria_bool(is_disabled),
                onmounted: move |evt| {
                    if let Some(n) = nav {
                        n.item_roving.register_mounted(idx, evt.data());
                    }
                },
                onfocus: move |_| {
                    if let Some(n) = nav {
                        n.item_roving.set_focused(idx);
                    }
                },
                onclick: move |_| {
                    if !(props.disabled)() {
                        bar.cancel_timers();
                        props.on_select.call(());
                        if bar.active_nav.peek().is_some() {
                            bar.active_nav.set(None);
                        }
                    }
                },
                onkeydown: move |evt: KeyboardEvent| handle_item_keydown(&bar, nav.as_ref(), idx, &evt),
                ..props.attributes,
                {props.children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Trigger;
    use super::*;
    use crate::core::{dom, use_roving_state, use_unique_id};
    use dioxus_vdom::NoOpMutations;

    #[test]
    fn open_popup_and_trigger_emit_matching_aria_and_data_open() {
        #[component]
        fn Harness() -> Element {
            let active_nav = use_signal(|| Some(0usize));
            let roving = use_roving_state(0);
            let hover_open = use_hook(|| CopyValue::new(None::<dom::TimeoutGuard>));
            let hover_close = use_hook(|| CopyValue::new(None::<dom::TimeoutGuard>));
            use_context_provider(|| NavbarCtx { active_nav, roving, hover_open, hover_close });
            let index = use_signal(|| 0usize);
            let popup_id = use_unique_id();
            let item_roving = use_roving_state(0);
            let pending_focus_first = use_signal(|| false);
            use_context_provider(|| NavCtx { index, popup_id, item_roving, pending_focus_first });
            rsx! {
                Trigger { "Docs" }
                Popup {
                    Item { href: "#a".to_string(), "Alpha" }
                    Item { disabled: true, "Beta" }
                }
            }
        }

        let mut dom = VirtualDom::new(Harness);
        dom.rebuild_in_place();
        dom.render_immediate(&mut NoOpMutations);
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"aria-controls=""#), "open navbar trigger missing aria-controls");
        assert!(html.contains(r#"data-slot="navbar-popup""#), "navbar popup missing: {html}");
        assert!(html.contains("data-open"), "navbar popup missing data-open: {html}");
        assert!(html.contains(r#"data-disabled="false""#), "enabled item missing data-disabled");
        assert!(html.contains(r#"data-disabled="true""#), "disabled item missing data-disabled");
    }
}
