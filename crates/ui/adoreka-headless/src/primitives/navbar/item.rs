//! Popup panel and navigation link/button items for `navbar` primitives.

use dioxus::prelude::*;

use super::{NavCtx, NavbarCtx};
use crate::core::{aria_bool, data_flag};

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
    let bar = use_context::<NavbarCtx>();
    let nav = use_context::<NavCtx>();
    if *bar.active_nav.read() != Some(*nav.index.read()) {
        return rsx! {};
    }
    let pid = nav.popup_id.read().clone();
    rsx! {
        div {
            id: "{pid}",
            "data-slot": "navbar-popup",
            "data-state": "open",
            "data-open": data_flag(true),
            ..props.attributes,
            {props.children}
        }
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
    let is_disabled = (props.disabled)();
    if let Some(href) = props.href {
        let safe_href = (!is_disabled).then_some(href);
        rsx! {
            a {
                href: safe_href,
                aria_current: props.current.then_some("page"),
                aria_disabled: is_disabled.then_some("true"),
                tabindex: is_disabled.then_some("-1"),
                "data-slot": "navbar-item",
                "data-disabled": data_flag(is_disabled),
                onclick: move |evt: MouseEvent| {
                    if (props.disabled)() {
                        evt.prevent_default();
                        return;
                    }
                    bar.cancel_timers();
                    props.on_select.call(());
                    bar.active_nav.set(None);
                },
                ..props.attributes,
                {props.children}
            }
        }
    } else {
        rsx! {
            button {
                r#type: "button",
                disabled: is_disabled,
                aria_disabled: is_disabled.then_some("true"),
                "data-slot": "navbar-item",
                "data-disabled": aria_bool(is_disabled),
                onclick: move |_| {
                    if !(props.disabled)() {
                        bar.cancel_timers();
                        props.on_select.call(());
                        if bar.active_nav.peek().is_some() {
                            bar.active_nav.set(None);
                        }
                    }
                },
                ..props.attributes,
                {props.children}
            }
        }
    }
}
