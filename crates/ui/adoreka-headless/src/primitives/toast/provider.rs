//! Compound RSX toast notification components with semantic `<ol>` / `<li>` structure.

use std::collections::HashMap;

use dioxus::prelude::*;

use super::context::{TimerState, Toasts};
use super::types::{ToastEntry, ToastPosition, ToastType, ToastVariant};
use crate::core::dom;
use crate::core::{merge_attributes, use_global_keydown_listener, use_unique_id};

/// Props for [`Provider`].
#[derive(Props, Clone, PartialEq)]
pub struct ProviderProps {
    /// Viewport placement position.
    #[props(default)]
    pub position: ToastPosition,
    /// Maximum number of concurrent queued toasts (oldest non-permanent toast is evicted when
    /// exceeded). `0` disables eviction.
    #[props(default = 5)]
    pub max_toasts: usize,
    /// Descendant application subtree.
    pub children: Element,
}

/// Provides a [`Toasts`] context queue for descendants.
#[component]
pub fn Provider(props: ProviderProps) -> Element {
    let items = use_signal(Vec::<ToastEntry>::new);
    let next_id = use_signal(|| 1usize);
    let max_prop = props.max_toasts;
    let mut max_toasts = use_signal(|| max_prop);
    use_effect(use_reactive!(|(max_prop,)| {
        if *max_toasts.peek() != max_prop {
            max_toasts.set(max_prop);
        }
    }));
    let timers = use_hook(|| CopyValue::new(HashMap::<usize, TimerState>::new()));
    use_context_provider(|| Toasts { items, next_id, max_items: max_toasts, timers });
    rsx! {
        div {
            "data-slot": "toast-provider",
            "data-position": props.position.as_str(),
            {props.children}
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Accessible region label.
    #[props(default = "Notifications".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom toast elements.
    #[props(default)]
    pub children: Element,
}

/// Live region listing queued notifications (`<div role="region"><ol>`).
#[component]
pub fn List(props: ListProps) -> Element {
    let mut toasts = use_context::<Toasts>();
    let entries = toasts.items.read().clone();
    let region_id = use_unique_id();
    let count = entries.len();
    use_global_keydown_listener("F6", move || {
        dom::focus_element_by_id(&region_id.peek());
    });
    let rid = region_id.read().clone();
    let merged = merge_attributes(vec![
        vec![Attribute::new("style", format!("--toast-count: {count};"), None, false)],
        props.attributes,
    ]);
    rsx! {
        div {
            id: "{rid}",
            role: "region",
            tabindex: "-1",
            aria_label: "{props.aria_label}",
            aria_live: "polite",
            ol {
                "data-slot": "toast-list",
                ..merged,
                for entry in entries {
                    Root {
                        key: "{entry.id}",
                        toast_id: Some(entry.id),
                        toast_type: entry.toast_type,
                        variant: entry.variant,
                        Title { "{entry.title}" }
                        if let Some(desc) = entry.description {
                            Description { "{desc}" }
                        }
                        if entry.dismissible {
                            Close {
                                on_close: move |()| toasts.dismiss(entry.id),
                                "×"
                            }
                        }
                    }
                }
                {props.children}
            }
        }
    }
}

/// Props for [`Root`] (aliased as [`Item`]).
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Optional queue entry identifier enabling hover/focus auto-dismiss pause and resume.
    #[props(default)]
    pub toast_id: Option<usize>,
    /// Semantic notification severity.
    #[props(default)]
    pub toast_type: ToastType,
    /// Visual emphasis variant.
    #[props(default)]
    pub variant: ToastVariant,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Title`], [`Description`], [`Action()`], and [`Close`] elements.
    pub children: Element,
}

/// Individual toast surface (`<li>` wrapping `role="alert"` for errors or `role="status"` otherwise).
#[component]
pub fn Root(props: RootProps) -> Element {
    let mut toasts = try_use_context::<Toasts>();
    let mut is_hovered = use_signal(|| false);
    let mut is_focused = use_signal(|| false);
    let toast_id = props.toast_id;
    let role = if props.toast_type == ToastType::Error { "alert" } else { "status" };
    rsx! {
        li {
            "data-slot": "toast",
            "data-type": props.toast_type.as_str(),
            "data-variant": props.variant.as_str(),
            onmouseenter: move |_| {
                is_hovered.set(true);
                if let (Some(ctx), Some(id)) = (toasts.as_mut(), toast_id) {
                    ctx.pause(id);
                }
            },
            onfocusin: move |_| {
                is_focused.set(true);
                if let (Some(ctx), Some(id)) = (toasts.as_mut(), toast_id) {
                    ctx.pause(id);
                }
            },
            onmouseleave: move |_| {
                is_hovered.set(false);
                if !*is_focused.peek()
                    && let (Some(ctx), Some(id)) = (toasts.as_mut(), toast_id)
                {
                    ctx.resume(id);
                }
            },
            onfocusout: move |_| {
                is_focused.set(false);
                if !*is_hovered.peek()
                    && let (Some(ctx), Some(id)) = (toasts.as_mut(), toast_id)
                {
                    ctx.resume(id);
                }
            },
            ..props.attributes,
            div { role: role, {props.children} }
        }
    }
}

/// Semantic alias for [`Root`] representing a single `<li>` toast item inside [`List`].
pub use Root as Item;
/// Props alias for [`RootProps`].
pub use RootProps as ItemProps;

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Heading text.
    pub children: Element,
}

/// Toast heading element.
#[component]
pub fn Title(props: TitleProps) -> Element {
    rsx! { div { "data-slot": "toast-title", ..props.attributes, {props.children} } }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting message text.
    pub children: Element,
}

/// Toast supporting description element.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    rsx! { div { "data-slot": "toast-description", ..props.attributes, {props.children} } }
}

/// Props for [`Action()`].
#[derive(Props, Clone, PartialEq)]
pub struct ActionProps {
    /// Callback invoked on activation.
    #[props(default)]
    pub on_click: Callback<MouseEvent>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Action label.
    pub children: Element,
}

/// Secondary action button inside a toast.
#[component]
pub fn Action(props: ActionProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            "data-slot": "toast-action",
            onclick: move |evt| props.on_click.call(evt),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Close`].
#[derive(Props, Clone, PartialEq)]
pub struct CloseProps {
    /// Accessible button label.
    #[props(default = "Dismiss notification".to_string())]
    pub aria_label: String,
    /// Callback fired when clicked.
    #[props(default)]
    pub on_close: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Close icon/label.
    #[props(default)]
    pub children: Element,
}

/// Button dismissing the toast notification.
#[component]
pub fn Close(props: CloseProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-slot": "toast-close",
            onclick: move |_| props.on_close.call(()),
            ..props.attributes,
            {props.children}
        }
    }
}
