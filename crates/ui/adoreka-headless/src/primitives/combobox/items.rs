//! Item, `ItemIndicator`, and Empty components for `combobox` primitives.

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::context::{
    ComboboxBaseCtx, ComboboxItemCtx, ComboboxValueCtx, default_combobox_filter, fallback_label,
};
use crate::core::{aria_bool, data_flag};

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps<T: Clone + PartialEq + 'static> {
    /// Zero-based position inside the popup.
    pub index: usize,
    /// Value emitted when selected.
    pub value: T,
    /// Optional filter/display text for non-`String` option values.
    #[props(default)]
    pub text_value: Option<String>,
    /// Disables selection for this option.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label content.
    pub children: Element,
}

/// Combobox option (`role="option"`, `aria-selected`, filtered by input query).
#[component]
pub fn Item<T: Clone + PartialEq + 'static>(props: ItemProps<T>) -> Element {
    let mut base = use_context::<ComboboxBaseCtx>();
    let mut val_ctx = use_context::<ComboboxValueCtx<T>>();
    let is_disabled = (base.disabled)() || (props.disabled)();
    let label =
        props.text_value.clone().or_else(|| fallback_label(&props.value)).unwrap_or_default();
    let idx = props.index;

    let mut label_sig = use_signal(|| label.clone());
    let label_sync = label.clone();
    use_effect(use_reactive!(|(label_sync,)| {
        if *label_sig.peek() != label_sync {
            label_sig.set(label_sync.clone());
        }
    }));
    let is_match = use_memo(move || {
        let lbl = label_sig.read();
        lbl.is_empty() || default_combobox_filter(&base.query.read(), &lbl)
    });

    let disabled_sig = props.disabled;
    use_effect(use_reactive!(|(idx,)| {
        let matches = !((base.disabled)() || disabled_sig()) && is_match();
        let present = base.matched.peek().contains(&idx);
        if matches && !present {
            base.matched.write().push(idx);
        } else if !matches && present {
            base.matched.write().retain(|&m| m != idx);
        }
    }));
    use_drop(move || {
        if let Ok(mut list) = base.matched.try_write() {
            list.retain(|&m| m != idx);
        }
    });

    let val_enter = props.value.clone();
    let label_enter = label.clone();
    use_effect(use_reactive!(|(idx, val_enter, label_enter)| {
        let pending = *base.pending_select.read();
        let disabled = (base.disabled)() || disabled_sig();
        let matches =
            label_enter.is_empty() || default_combobox_filter(&base.query.peek(), &label_enter);
        if !disabled && pending == Some(idx) && matches {
            base.pending_select.set(None);
            val_ctx.selected.set(Some(val_enter.clone()));
            if !label_enter.is_empty() {
                base.query.set(label_enter.clone());
            }
            val_ctx.on_change.call(val_enter.clone());
            base.set_open.call(false);
        }
    }));

    let next_val = props.value.clone();
    let mut val_sel = use_signal(|| next_val.clone());
    use_effect(use_reactive!(|(next_val,)| {
        if *val_sel.peek() != next_val {
            val_sel.set(next_val.clone());
        }
    }));
    let selected = use_memo(move || val_ctx.selected.read().as_ref() == Some(&*val_sel.read()));
    use_context_provider(|| ComboboxItemCtx { selected });

    if !is_match() {
        return rsx! {};
    }

    let is_selected = selected();
    let pid = base.popup_id.read().clone();
    let opt_id = format!("{pid}-opt-{idx}");
    let val_select = props.value;
    let label_select = label;
    let select_item = move || {
        if !((base.disabled)() || (props.disabled)()) {
            val_ctx.selected.set(Some(val_select.clone()));
            if !label_select.is_empty() {
                base.query.set(label_select.clone());
            }
            val_ctx.on_change.call(val_select.clone());
            base.set_open.call(false);
        }
    };
    let mut select_click = select_item.clone();
    let mut select_key = select_item;
    rsx! {
        div {
            id: "{opt_id}",
            role: "option",
            aria_disabled: is_disabled.then_some("true"),
            aria_selected: aria_bool(is_selected),
            "data-slot": "combobox-item",
            "data-disabled": data_flag(is_disabled),
            "data-selected": aria_bool(is_selected),
            "data-highlighted": aria_bool(*base.roving.focused_index.read() == idx),
            onmousedown: move |evt| evt.prevent_default(),
            onclick: move |_| select_click(),
            onkeydown: move |evt: KeyboardEvent| {
                use dioxus::prelude::keyboard_types::{Key, NamedKey};
                if matches!(evt.key(), Key::Named(NamedKey::Enter))
                    || matches!(evt.key(), Key::Character(ref ch) if ch == " ")
                {
                    evt.prevent_default();
                    select_key();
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
    /// Indicator markup.
    pub children: Element,
}

/// Decorative indicator rendered only when the enclosing [`Item`] is selected.
#[component]
pub fn ItemIndicator(props: ItemIndicatorProps) -> Element {
    let ctx = use_context::<ComboboxItemCtx>();
    if !(ctx.selected)() {
        return rsx! {};
    }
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

/// Message shown only when no combobox options match the active query.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    let ctx = use_context::<ComboboxBaseCtx>();
    if !ctx.matched.read().is_empty() {
        return rsx! {};
    }
    rsx! { div { role: "presentation", "data-slot": "combobox-empty", ..props.attributes, {props.children} } }
}
