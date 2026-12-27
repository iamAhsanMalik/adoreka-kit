//! Compound RSX components for `combobox` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::context::{
    ComboboxBaseCtx, ComboboxItemCtx, ComboboxValueCtx, default_combobox_filter, fallback_label,
};
use crate::core::{
    aria_bool, use_controlled, use_escape_layer, use_outside_dismiss, use_roving_state,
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
    let roving = use_roving_state(0);
    let root_id = use_unique_id();
    let popup_id = use_unique_id();
    let matched = use_signal(Vec::new);
    let pending_select = use_signal(|| None::<usize>);

    use_context_provider(|| ComboboxBaseCtx {
        open,
        set_open,
        query,
        roving,
        popup_id,
        matched,
        pending_select,
    });
    use_context_provider(|| ComboboxValueCtx { selected, on_change: props.on_value_change });
    use_outside_dismiss(root_id, move || {
        if open() {
            set_open.call(false);
        }
    });
    use_escape_layer(open, move || {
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
    let mut ctx = use_context::<ComboboxBaseCtx>();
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
                ctx.roving.set_focused(0);
                ctx.set_open.call(true);
            },
            onkeydown: move |evt: KeyboardEvent| {
                let mut matches = ctx.matched.peek().clone();
                matches.sort_unstable();
                let cur = *ctx.roving.focused_index.peek();
                match evt.key() {
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        ctx.set_open.call(true);
                        if !matches.is_empty() {
                            let pos = matches.iter().position(|&m| m == cur);
                            let next = pos.map_or(0, |p| (p + 1) % matches.len());
                            ctx.roving.set_focused(matches[next]);
                        }
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        if !matches.is_empty() {
                            let pos = matches.iter().position(|&m| m == cur);
                            let next = pos
                                .filter(|&p| p > 0)
                                .map_or(matches.len() - 1, |p| p - 1);
                            ctx.roving.set_focused(matches[next]);
                        }
                    }
                    Key::Named(NamedKey::Home) => {
                        if let Some(&first) = matches.first() {
                            ctx.roving.set_focused(first);
                        }
                    }
                    Key::Named(NamedKey::End) => {
                        if let Some(&last) = matches.last() {
                            ctx.roving.set_focused(last);
                        }
                    }
                    Key::Named(NamedKey::Enter) if (ctx.open)() => {
                        evt.prevent_default();
                        let target = if matches.contains(&cur) {
                            Some(cur)
                        } else {
                            matches.first().copied()
                        };
                        ctx.pending_select.set(target);
                    }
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
    let ctx = use_context::<ComboboxBaseCtx>();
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
    /// Optional filter/display text for non-`String` option values.
    #[props(default)]
    pub text_value: Option<String>,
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
    let label =
        props.text_value.clone().or_else(|| fallback_label(&props.value)).unwrap_or_default();
    let idx = props.index;
    let label_filter = label.clone();
    let is_match = label.is_empty() || default_combobox_filter(&base.query.read(), &label);

    use_effect(move || {
        let matches =
            label_filter.is_empty() || default_combobox_filter(&base.query.read(), &label_filter);
        let present = base.matched.peek().contains(&idx);
        if matches && !present {
            base.matched.write().push(idx);
        } else if !matches && present {
            base.matched.write().retain(|&m| m != idx);
        }
    });
    use_drop(move || {
        base.matched.write().retain(|&m| m != idx);
    });

    let val_enter = props.value.clone();
    let label_enter = label.clone();
    use_effect(move || {
        let pending = *base.pending_select.read();
        let matches =
            label_enter.is_empty() || default_combobox_filter(&base.query.peek(), &label_enter);
        if pending == Some(idx) && matches {
            base.pending_select.set(None);
            val_ctx.selected.set(Some(val_enter.clone()));
            if !label_enter.is_empty() {
                base.query.set(label_enter.clone());
            }
            val_ctx.on_change.call(val_enter.clone());
            base.set_open.call(false);
        }
    });

    let val_sel = props.value.clone();
    let selected = use_memo(move || val_ctx.selected.read().as_ref() == Some(&val_sel));
    use_context_provider(|| ComboboxItemCtx { selected });

    if !is_match {
        return rsx! {};
    }

    let is_selected = selected();
    let pid = base.popup_id.read().clone();
    let opt_id = format!("{pid}-opt-{idx}");
    let val_click = props.value;
    let label_click = label;
    rsx! {
        button {
            id: "{opt_id}",
            r#type: "button",
            role: "option",
            aria_selected: aria_bool(is_selected),
            "data-slot": "combobox-item",
            "data-highlighted": (*base.roving.focused_index.read() == idx).then_some(""),
            onclick: move |_| {
                val_ctx.selected.set(Some(val_click.clone()));
                if !label_click.is_empty() {
                    base.query.set(label_click.clone());
                }
                val_ctx.on_change.call(val_click.clone());
                base.set_open.call(false);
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
    rsx! { div { "data-slot": "combobox-empty", ..props.attributes, {props.children} } }
}
