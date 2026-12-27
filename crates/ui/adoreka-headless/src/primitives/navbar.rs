//! Accessible navigation menu bar primitives (`<nav>`, expandable submenus).

use dioxus::prelude::*;

use crate::core::{
    aria_bool, data_flag, use_escape_layer, use_outside_dismiss_when, use_unique_id,
};

#[derive(Clone, Copy)]
struct NavbarCtx {
    active_nav: Signal<Option<usize>>,
}

#[derive(Clone, Copy)]
struct NavCtx {
    index: usize,
    popup_id: Signal<String>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Accessible navigation landmark label.
    #[props(default = "Main navigation".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Nav`] sections or links.
    pub children: Element,
}

/// Top-level navigation bar landmark (`<nav>`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let mut active_nav = use_signal(|| None::<usize>);
    let root_id = use_unique_id();
    let has_active = use_memo(move || active_nav.read().is_some());
    use_context_provider(|| NavbarCtx { active_nav });
    use_outside_dismiss_when(root_id, has_active, move || {
        if active_nav.peek().is_some() {
            active_nav.set(None);
        }
    });
    use_escape_layer(has_active, move || active_nav.set(None));

    let rid = root_id.read().clone();
    rsx! {
        nav {
            id: "{rid}",
            aria_label: "{props.aria_label}",
            "data-slot": "navbar",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Nav`].
#[derive(Props, Clone, PartialEq)]
pub struct NavProps {
    /// Zero-based index identifying this expandable navigation section.
    pub index: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Expandable navigation group inside [`Root`].
#[component]
pub fn Nav(props: NavProps) -> Element {
    let bar = use_context::<NavbarCtx>();
    let popup_id = use_unique_id();
    use_context_provider(|| NavCtx { index: props.index, popup_id });
    let is_open = *bar.active_nav.read() == Some(props.index);
    rsx! {
        div {
            "data-slot": "navbar-nav",
            "data-state": if is_open { "open" } else { "closed" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Disables toggling this nav group.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label.
    pub children: Element,
}

/// Button toggling the sibling [`Popup`] panel (`aria-expanded`, `aria-controls`).
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut bar = use_context::<NavbarCtx>();
    let nav = use_context::<NavCtx>();
    let is_open = *bar.active_nav.read() == Some(nav.index);
    let is_disabled = (props.disabled)();
    let pid = nav.popup_id.read().clone();

    rsx! {
        button {
            r#type: "button",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            disabled: is_disabled,
            "data-slot": "navbar-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onmouseenter: move |_| {
                let cur = *bar.active_nav.peek();
                if cur.is_some() && cur != Some(nav.index) && !(props.disabled)() {
                    bar.active_nav.set(Some(nav.index));
                }
            },
            onclick: move |_| {
                if !(props.disabled)() {
                    let cur = *bar.active_nav.peek();
                    let next = if cur == Some(nav.index) { None } else { Some(nav.index) };
                    if cur != next {
                        bar.active_nav.set(next);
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
    /// Navigation links or [`Item`] entries.
    pub children: Element,
}

/// Dropdown panel belonging to an active [`Nav`] group.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let bar = use_context::<NavbarCtx>();
    let nav = use_context::<NavCtx>();
    if *bar.active_nav.read() != Some(nav.index) {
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
    /// Disables button mode items.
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
        rsx! {
            a {
                href: "{href}",
                aria_current: props.current.then_some("page"),
                "data-slot": "navbar-item",
                onclick: move |_| {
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
