//! Accessible single- and multi-select listbox primitives (`role="listbox"`, `role="option"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{Orientation, aria_bool, data_flag, dom, roving_next_index, use_unique_id};

#[derive(Clone, Copy)]
struct ListboxCtx<T: Clone + PartialEq + 'static> {
    selected: Signal<Vec<T>>,
    multiple: bool,
    horizontal: bool,
    disabled: ReadSignal<bool>,
    focused_index: Signal<usize>,
    item_count: Signal<usize>,
    list_id: Signal<String>,
    on_change: Callback<Vec<T>>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps<T: Clone + PartialEq + 'static> {
    /// Initial selected values.
    #[props(default)]
    pub default_value: Vec<T>,
    /// Allows selecting multiple options simultaneously (`aria-multiselectable="true"`).
    #[props(default = false)]
    pub multiple: bool,
    /// Horizontal navigation when `true`, vertical when `false`.
    #[props(default = false)]
    pub horizontal: bool,
    /// Disables all options.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when selection changes.
    #[props(default)]
    pub on_value_change: Callback<Vec<T>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`OptionItem`] buttons.
    pub children: Element,
}

/// Top-level listbox container exposing `role="listbox"` and roving tabindex.
#[component]
pub fn Root<T: Clone + PartialEq + 'static>(props: RootProps<T>) -> Element {
    let selected = use_signal(|| props.default_value);
    let focused_index = use_signal(|| 0usize);
    let item_count = use_signal(|| 0usize);
    let list_id = use_unique_id();

    use_context_provider(|| ListboxCtx {
        selected,
        multiple: props.multiple,
        horizontal: props.horizontal,
        disabled: props.disabled,
        focused_index,
        item_count,
        list_id,
        on_change: props.on_value_change,
    });

    let orientation =
        if props.horizontal { Orientation::Horizontal } else { Orientation::Vertical };
    let lid = list_id.read().clone();
    rsx! {
        div {
            id: "{lid}",
            role: "listbox",
            aria_orientation: orientation.as_str(),
            aria_multiselectable: aria_bool(props.multiple),
            "data-slot": "listbox",
            "data-orientation": orientation.as_str(),
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`OptionItem`].
#[derive(Props, Clone, PartialEq)]
pub struct OptionProps<T: Clone + PartialEq + 'static> {
    /// Zero-based position inside [`Root`].
    pub index: usize,
    /// Option value emitted when selected.
    pub value: T,
    /// Disables this option.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Option label content.
    pub children: Element,
}

/// Selectable listbox option (`role="option"`, `aria-selected`, roving `tabindex`).
#[component]
pub fn OptionItem<T: Clone + PartialEq + 'static>(props: OptionProps<T>) -> Element {
    let mut ctx = use_context::<ListboxCtx<T>>();
    use_hook(move || {
        let next = (*ctx.item_count.peek()).max(props.index + 1);
        ctx.item_count.set(next);
    });

    let is_selected = ctx.selected.read().contains(&props.value);
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let tab_index = if *ctx.focused_index.read() == props.index { 0 } else { -1 };
    let lid = ctx.list_id.read().clone();
    let opt_id = format!("{lid}-opt-{}", props.index);
    let val = props.value.clone();

    rsx! {
        button {
            id: "{opt_id}",
            r#type: "button",
            role: "option",
            aria_selected: aria_bool(is_selected),
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "listbox-option",
            "data-state": if is_selected { "selected" } else { "unselected" },
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.focused_index.set(props.index),
            onclick: move |_| {
                if is_disabled {
                    return;
                }
                let mut next = ctx.selected.read().clone();
                if ctx.multiple {
                    if let Some(pos) = next.iter().position(|v| v == &val) {
                        next.remove(pos);
                    } else {
                        next.push(val.clone());
                    }
                } else {
                    next = vec![val.clone()];
                }
                ctx.selected.set(next.clone());
                ctx.on_change.call(next);
            },
            onkeydown: move |evt: KeyboardEvent| {
                let count = *ctx.item_count.read();
                let next = match evt.key() {
                    Key::Named(NamedKey::ArrowDown) if !ctx.horizontal => {
                        Some(roving_next_index(props.index, count, 1, true))
                    }
                    Key::Named(NamedKey::ArrowUp) if !ctx.horizontal => {
                        Some(roving_next_index(props.index, count, -1, true))
                    }
                    Key::Named(NamedKey::ArrowRight) if ctx.horizontal => {
                        Some(roving_next_index(props.index, count, 1, true))
                    }
                    Key::Named(NamedKey::ArrowLeft) if ctx.horizontal => {
                        Some(roving_next_index(props.index, count, -1, true))
                    }
                    Key::Named(NamedKey::Home) => Some(0),
                    Key::Named(NamedKey::End) => Some(count.saturating_sub(1)),
                    _ => None,
                };
                if let Some(target) = next {
                    evt.prevent_default();
                    ctx.focused_index.set(target);
                    dom::focus_element_by_id(&format!("{lid}-opt-{target}"));
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching upstream naming (`Listbox::Option`).
pub use OptionItem as Option;
