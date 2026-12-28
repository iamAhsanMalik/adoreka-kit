//! Accessible single- and multi-select listbox primitives (`role="listbox"`, `role="option"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    Orientation, RovingState, aria_bool, data_flag, merge_attributes, use_controlled,
    use_roving_state, use_unique_id,
};

struct ListboxCtx<T: Clone + PartialEq + 'static> {
    selected: Memo<Vec<T>>,
    set_selected: Callback<Vec<T>>,
    multiple: Signal<bool>,
    horizontal: Signal<bool>,
    roving_loop: ReadSignal<Option<bool>>,
    disabled: ReadSignal<bool>,
    roving: RovingState,
}

// Manual Clone/Copy avoids an unnecessary T: Clone/Copy bound from #[derive(Clone, Copy)].
#[allow(clippy::expl_impl_clone_on_copy)]
impl<T: Clone + PartialEq + 'static> Clone for ListboxCtx<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Clone + PartialEq + 'static> Copy for ListboxCtx<T> {}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps<T: Clone + PartialEq + 'static> {
    /// Controlled selected values.
    #[props(default)]
    pub value: ReadSignal<Option<Vec<T>>>,
    /// Initial selected values.
    #[props(default)]
    pub default_value: Vec<T>,
    /// Allows selecting multiple options simultaneously (`aria-multiselectable="true"`).
    #[props(default = false)]
    pub multiple: bool,
    /// Horizontal navigation when `true`, vertical when `false`.
    #[props(default = false)]
    pub horizontal: bool,
    /// Wraps keyboard roving focus at ends when `true` (defaults to `true`).
    #[props(default)]
    pub roving_loop: ReadSignal<Option<bool>>,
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
    let (selected, set_selected) =
        use_controlled(props.value, props.default_value, props.on_value_change);
    let multiple_prop = props.multiple;
    let horizontal_prop = props.horizontal;
    let mut multiple = use_signal(|| multiple_prop);
    let mut horizontal = use_signal(|| horizontal_prop);
    use_effect(use_reactive!(|(multiple_prop, horizontal_prop)| {
        if *multiple.peek() != multiple_prop {
            multiple.set(multiple_prop);
        }
        if *horizontal.peek() != horizontal_prop {
            horizontal.set(horizontal_prop);
        }
    }));
    let roving = use_roving_state(0);
    let list_id = use_unique_id();
    use_sync_explicit_id(list_id, &props.attributes);

    use_context_provider(|| ListboxCtx {
        selected,
        set_selected,
        multiple,
        horizontal,
        roving_loop: props.roving_loop,
        disabled: props.disabled,
        roving,
    });

    let orientation =
        if props.horizontal { Orientation::Horizontal } else { Orientation::Vertical };
    let lid = list_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", lid, None, false)], props.attributes]);
    rsx! {
        div {
            role: "listbox",
            aria_orientation: orientation.as_str(),
            aria_multiselectable: aria_bool(props.multiple),
            "data-slot": "listbox",
            "data-orientation": orientation.as_str(),
            "data-disabled": data_flag((props.disabled)()),
            ..merged,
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
    let ctx = use_context::<ListboxCtx<T>>();
    let is_selected = ctx.selected.read().contains(&props.value);
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let opt_id = ctx.roving.item_id(props.index);
    ctx.roving.register(props.index, opt_id.clone(), is_disabled);
    let tab_index = if ctx.roving.is_tab_stop(props.index) { 0 } else { -1 };
    let val = props.value.clone();

    rsx! {
        button {
            id: "{opt_id}",
            r#type: "button",
            role: "option",
            aria_selected: aria_bool(is_selected),
            aria_disabled: is_disabled.then_some("true"),
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "listbox-option",
            "data-state": if is_selected { "selected" } else { "unselected" },
            "data-disabled": data_flag(is_disabled),
            onmounted: move |evt| ctx.roving.register_mounted(props.index, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(props.index),
            onclick: move |_| {
                if (ctx.disabled)() || (props.disabled)() {
                    return;
                }
                let mut next = ctx.selected.peek().clone();
                if *ctx.multiple.peek() {
                    if let Some(pos) = next.iter().position(|v| v == &val) {
                        next.remove(pos);
                    } else {
                        next.push(val.clone());
                    }
                } else {
                    if next.len() == 1 && next.first() == Some(&val) {
                        return;
                    }
                    next = vec![val.clone()];
                }
                ctx.set_selected.call(next);
            },
            onkeydown: move |evt: KeyboardEvent| {
                let horiz = *ctx.horizontal.peek();
                let should_loop = ctx.roving_loop.peek().unwrap_or(true);
                match evt.key() {
                    Key::Named(NamedKey::ArrowDown) if !horiz => {
                        evt.prevent_default();
                        ctx.roving.focus_move(props.index, 1, should_loop);
                    }
                    Key::Named(NamedKey::ArrowUp) if !horiz => {
                        evt.prevent_default();
                        ctx.roving.focus_move(props.index, -1, should_loop);
                    }
                    Key::Named(NamedKey::ArrowRight) if horiz => {
                        evt.prevent_default();
                        ctx.roving.focus_move(props.index, 1, should_loop);
                    }
                    Key::Named(NamedKey::ArrowLeft) if horiz => {
                        evt.prevent_default();
                        ctx.roving.focus_move(props.index, -1, should_loop);
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        ctx.roving.focus_first();
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        ctx.roving.focus_last();
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching upstream naming (`Listbox::Option`).
pub use OptionItem as Option;
