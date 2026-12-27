//! Popup, Group, `GroupLabel`, Item, and `ItemIndicator` components for `select` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::{SelectBaseCtx, SelectItemCtx, SelectValueCtx, fallback_label};
use crate::core::{ContentAlign, ContentSide, FloatingOptions, aria_bool, data_flag, use_floating};

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Preferred side relative to the trigger.
    #[props(default)]
    pub side: ContentSide,
    /// Alignment along the trigger axis.
    #[props(default = ContentAlign::Start)]
    pub align: ContentAlign,
    /// Offset gap between trigger and listbox popup in pixels.
    #[props(default = 6.0)]
    pub side_offset: f64,
    /// Automatically flip/shift within the viewport using `use_floating` on `wasm32`.
    #[props(default = true)]
    pub auto_position: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Group`] and [`Item`] elements.
    pub children: Element,
}

/// Dropdown listbox container (`role="listbox"`).
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<SelectBaseCtx>();
    let floating = use_floating(
        ctx.open,
        ctx.trigger_id,
        ctx.popup_id,
        FloatingOptions {
            side: props.side,
            align: props.align,
            side_offset: props.side_offset,
            ..FloatingOptions::default()
        },
    );
    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    let placement = if props.auto_position { floating.read().clone() } else { None };
    let (side_attr, align_attr, style_attr) = match placement {
        Some(pos) => (pos.side.as_str(), pos.align.as_str(), Some(pos.style)),
        None => (props.side.as_str(), props.align.as_str(), None),
    };
    rsx! {
        div {
            id: "{pid}",
            role: "listbox",
            aria_multiselectable: aria_bool(ctx.multiple),
            "data-slot": "select-popup",
            "data-state": "open",
            "data-side": side_attr,
            "data-align": align_attr,
            style: style_attr,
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
    /// Optional display/typeahead text for non-`String` option values.
    #[props(default)]
    pub text_value: Option<String>,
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
    let mut base = use_context::<SelectBaseCtx>();
    let mut val_ctx = use_context::<SelectValueCtx<T>>();
    let is_disabled = (base.disabled)() || (props.disabled)();
    let item_id = base.roving.item_id(props.index);
    base.roving.register(props.index, item_id.clone(), is_disabled);

    let item_label = props.text_value.clone().or_else(|| fallback_label(&props.value));
    let reg_label = item_label.clone().unwrap_or_default().to_lowercase();
    let idx = props.index;
    use_effect(use_reactive!(|(idx, reg_label)| {
        if reg_label.is_empty() {
            return;
        }
        let existing =
            base.item_labels.peek().iter().find(|(i, _)| *i == idx).map(|(_, s)| s.clone());
        if existing.as_deref() != Some(reg_label.as_str()) {
            let mut list = base.item_labels.write();
            if let Some(entry) = list.iter_mut().find(|(i, _)| *i == idx) {
                entry.1.clone_from(&reg_label);
            } else {
                list.push((idx, reg_label.clone()));
            }
        }
    }));

    let next_val = props.value.clone();
    let mut val_sel = use_signal(|| next_val.clone());
    use_effect(use_reactive!(|(next_val,)| {
        if *val_sel.peek() != next_val {
            val_sel.set(next_val.clone());
        }
    }));
    let selected = use_memo(move || val_ctx.is_selected(&val_sel.read()));
    use_context_provider(|| SelectItemCtx { selected });

    let is_selected = selected();
    let tab_index = if base.roving.is_tab_stop(props.index) { 0 } else { -1 };
    let val_click = props.value;
    let label_click = item_label;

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
            onfocus: move |_| base.roving.set_focused(props.index),
            onclick: move |_| {
                if !is_disabled {
                    val_ctx.select_value(&mut base, val_click.clone(), label_click.clone());
                }
            },
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::ArrowDown) => {
                    evt.prevent_default();
                    base.roving.focus_move(props.index, 1, true);
                }
                Key::Named(NamedKey::ArrowUp) => {
                    evt.prevent_default();
                    base.roving.focus_move(props.index, -1, true);
                }
                Key::Named(NamedKey::Home) => {
                    evt.prevent_default();
                    base.roving.focus_first();
                }
                Key::Named(NamedKey::End) => {
                    evt.prevent_default();
                    base.roving.focus_last();
                }
                Key::Character(ch) => {
                    let ch_lower = ch.to_lowercase();
                    let mut buf = base.typeahead.write();
                    buf.push_str(&ch_lower);
                    let prefix = buf.clone();
                    drop(buf);
                    let labels = base.item_labels.peek();
                    if let Some((t, _)) = labels.iter().find(|(_, lbl)| lbl.starts_with(&prefix)) {
                        base.roving.focus_index(*t);
                    } else if let Some((t, _)) =
                        labels.iter().find(|(_, lbl)| lbl.starts_with(&ch_lower))
                    {
                        *base.typeahead.write() = ch_lower;
                        base.roving.focus_index(*t);
                    } else {
                        base.typeahead.write().clear();
                    }
                }
                Key::Named(_) => {}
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

/// Decorative indicator rendered only when the enclosing [`Item`] is selected.
#[component]
pub fn ItemIndicator(props: ItemIndicatorProps) -> Element {
    let ctx = use_context::<SelectItemCtx>();
    if !(ctx.selected)() {
        return rsx! {};
    }
    rsx! { span { aria_hidden: "true", "data-slot": "select-item-indicator", ..props.attributes, {props.children} } }
}
