//! Popup, Group, `GroupLabel`, Item, and `ItemIndicator` components for `select` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::SelectCtx;
use crate::core::{aria_bool, data_flag, dom, roving_next_index};

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Group`] and [`Item`] elements.
    pub children: Element,
}

/// Dropdown listbox container (`role="listbox"`).
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<SelectCtx<String>>();
    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    rsx! {
        div {
            id: "{pid}",
            role: "listbox",
            aria_multiselectable: aria_bool(ctx.multiple),
            "data-slot": "select-popup",
            "data-state": "open",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`GroupLabel`] and [`Item`] elements.
    pub children: Element,
}

/// Logical option group (`role="group"`).
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! { div { role: "group", "data-slot": "select-group", ..props.attributes, {props.children} } }
}

/// Props for [`GroupLabel`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupLabelProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Group heading text.
    pub children: Element,
}

/// Non-interactive heading labeling a [`Group`].
#[component]
pub fn GroupLabel(props: GroupLabelProps) -> Element {
    rsx! { div { "data-slot": "select-group-label", ..props.attributes, {props.children} } }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps<T: Clone + PartialEq + 'static> {
    /// Zero-based position inside the popup.
    pub index: usize,
    /// Option value.
    pub value: T,
    /// Disables this option.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label content.
    pub children: Element,
}

/// Selectable option (`role="option"`, `aria-selected`, keyboard roving + typeahead).
#[component]
pub fn Item<T: Clone + PartialEq + 'static>(props: ItemProps<T>) -> Element {
    let mut ctx = use_context::<SelectCtx<T>>();
    use_hook(move || {
        let next = (*ctx.item_count.peek()).max(props.index + 1);
        ctx.item_count.set(next);
    });
    let is_selected = ctx.is_selected(&props.value);
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let tab_index = if *ctx.focused_index.read() == props.index { 0 } else { -1 };
    let pid = ctx.popup_id.read().clone();
    let item_id = format!("{pid}-item-{}", props.index);
    let val = props.value.clone();
    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "option",
            aria_selected: aria_bool(is_selected),
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "select-item",
            "data-state": if is_selected { "selected" } else { "unselected" },
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.focused_index.set(props.index),
            onclick: move |_| { if !is_disabled { ctx.select_value(val.clone()); } },
            onkeydown: move |evt: KeyboardEvent| {
                let count = *ctx.item_count.read();
                let next = match evt.key() {
                    Key::Named(NamedKey::ArrowDown) => Some(roving_next_index(props.index, count, 1, true)),
                    Key::Named(NamedKey::ArrowUp) => Some(roving_next_index(props.index, count, -1, true)),
                    Key::Named(NamedKey::Home) => Some(0),
                    Key::Named(NamedKey::End) => Some(count.saturating_sub(1)),
                    Key::Character(ch) => { ctx.typeahead.write().push_str(&ch.to_lowercase()); None }
                    Key::Named(_) => None,
                };
                if let Some(target) = next {
                    evt.prevent_default();
                    ctx.focused_index.set(target);
                    dom::focus_element_by_id(&format!("{pid}-item-{target}"));
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`ItemIndicator`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemIndicatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Indicator content (e.g. checkmark).
    pub children: Element,
}

/// Decorative indicator rendered inside a selected [`Item`].
#[component]
pub fn ItemIndicator(props: ItemIndicatorProps) -> Element {
    rsx! { span { aria_hidden: "true", "data-slot": "select-item-indicator", ..props.attributes, {props.children} } }
}
