//! Compound RSX components for `combobox` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::ComboboxCtx;
use crate::core::{
    aria_bool, roving_next_index, use_controlled, use_global_escape_listener, use_outside_dismiss,
    use_unique_id,
};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps<T: Clone + PartialEq + 'static> {
    /// Controlled open state.
    pub open: ReadSignal<Option<bool>>,
    /// Default open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Callback fired when an option is selected.
    #[props(default)]
    pub on_value_change: Callback<T>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Input`] and [`Popup`] elements.
    pub children: Element,
}

/// Top-level combobox coordinator.
#[component]
pub fn Root<T: Clone + PartialEq + 'static>(props: RootProps<T>) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let query = use_signal(String::new);
    let selected = use_signal(|| None::<T>);
    let focused_index = use_signal(|| 0usize);
    let item_count = use_signal(|| 0usize);
    let root_id = use_unique_id();
    let popup_id = use_unique_id();

    use_context_provider(|| ComboboxCtx {
        open,
        set_open,
        query,
        selected,
        focused_index,
        item_count,
        popup_id,
        on_change: props.on_value_change,
    });
    use_outside_dismiss(root_id, move || {
        if open() {
            set_open.call(false);
        }
    });
    use_global_escape_listener(move || {
        if open() {
            set_open.call(false);
        }
    });

    let rid = root_id.read().clone();
    rsx! {
        div {
            id: "{rid}",
            "data-slot": "combobox",
            "data-state": if open() { "open" } else { "closed" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Placeholder text.
    #[props(default)]
    pub placeholder: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Text input driving combobox filtering (`role="combobox"`, `aria-autocomplete="list"`).
#[component]
pub fn Input(props: InputProps) -> Element {
    let mut ctx = use_context::<ComboboxCtx<String>>();
    let is_open = (ctx.open)();
    let pid = ctx.popup_id.read().clone();
    let active_id = ctx.focused_option_id();
    let val = ctx.query.read().clone();

    rsx! {
        input {
            r#type: "text",
            role: "combobox",
            aria_autocomplete: "list",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            aria_activedescendant: is_open.then_some(active_id),
            value: "{val}",
            placeholder: "{props.placeholder}",
            "data-slot": "combobox-input",
            oninput: move |evt| {
                ctx.query.set(evt.value());
                ctx.focused_index.set(0);
                ctx.set_open.call(true);
            },
            onkeydown: move |evt: KeyboardEvent| {
                let count = *ctx.item_count.read();
                let current = *ctx.focused_index.read();
                match evt.key() {
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        ctx.set_open.call(true);
                        ctx.focused_index.set(roving_next_index(current, count, 1, true));
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        ctx.focused_index.set(roving_next_index(current, count, -1, true));
                    }
                    Key::Named(NamedKey::Home) => ctx.focused_index.set(0),
                    Key::Named(NamedKey::End) => ctx.focused_index.set(count.saturating_sub(1)),
                    _ => {}
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] and [`Empty`] elements.
    pub children: Element,
}

/// Filtered listbox popup (`role="listbox"`).
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<ComboboxCtx<String>>();
    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    rsx! {
        div {
            id: "{pid}",
            role: "listbox",
            "data-slot": "combobox-popup",
            "data-state": "open",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps<T: Clone + PartialEq + 'static> {
    /// Zero-based position inside the popup.
    pub index: usize,
    /// Value emitted when selected.
    pub value: T,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label content.
    pub children: Element,
}

/// Combobox option (`role="option"`, `aria-selected`).
#[component]
pub fn Item<T: Clone + PartialEq + 'static>(props: ItemProps<T>) -> Element {
    let mut ctx = use_context::<ComboboxCtx<T>>();
    use_hook(move || {
        let next = (*ctx.item_count.peek()).max(props.index + 1);
        ctx.item_count.set(next);
    });
    let is_selected = ctx.selected.read().as_ref() == Some(&props.value);
    let pid = ctx.popup_id.read().clone();
    let opt_id = format!("{pid}-opt-{}", props.index);
    let val = props.value.clone();
    rsx! {
        button {
            id: "{opt_id}",
            r#type: "button",
            role: "option",
            aria_selected: aria_bool(is_selected),
            "data-slot": "combobox-item",
            "data-highlighted": (*ctx.focused_index.read() == props.index).then_some(""),
            onclick: move |_| {
                ctx.selected.set(Some(val.clone()));
                ctx.on_change.call(val.clone());
                ctx.set_open.call(false);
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
    /// Indicator markup.
    pub children: Element,
}

/// Decorative indicator rendered inside a selected [`Item`].
#[component]
pub fn ItemIndicator(props: ItemIndicatorProps) -> Element {
    rsx! { span { aria_hidden: "true", "data-slot": "combobox-item-indicator", ..props.attributes, {props.children} } }
}

/// Props for [`Empty`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Empty-state message.
    pub children: Element,
}

/// Message shown when no combobox options match the active query.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    rsx! { div { "data-slot": "combobox-empty", ..props.attributes, {props.children} } }
}
