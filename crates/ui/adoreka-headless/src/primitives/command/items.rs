//! Command list groups, headings, empty state, selectable items, and separators.

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::{CommandCtx, item_matches_query, remove_visible_slot, sync_visible_slot};
use crate::core::{aria_bool, data_flag};

/// Props for [`Empty`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Empty-state message.
    pub children: Element,
}

/// Empty-state message when no commands match the filter.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    let ctx = use_context::<CommandCtx>();
    if !ctx.visible_items.read().is_empty() {
        return rsx! {};
    }
    rsx! { div { "data-slot": "command-empty", ..props.attributes, {props.children} } }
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

/// Command section group (`role="group"`).
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! { div { role: "group", "data-slot": "command-group", ..props.attributes, {props.children} } }
}

/// Props for [`GroupLabel`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupLabelProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Group heading.
    pub children: Element,
}

/// Non-interactive group heading.
#[component]
pub fn GroupLabel(props: GroupLabelProps) -> Element {
    rsx! { div { "data-slot": "command-group-label", ..props.attributes, {props.children} } }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Zero-based position inside the command list.
    pub index: usize,
    /// Command identifier emitted on activation.
    pub value: String,
    /// Optional human-readable label used for case-insensitive query filtering.
    #[props(default)]
    pub label: Option<String>,
    /// Optional additional search keywords used for case-insensitive query filtering.
    #[props(default)]
    pub keywords: Option<String>,
    /// Disables this command.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label content.
    pub children: Element,
}

/// Selectable command entry (`role="option"`, `aria-selected`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx = use_context::<CommandCtx>();
    let is_disabled = (props.disabled)();
    let index = props.index;
    let value = props.value.clone();
    let matches = item_matches_query(
        &ctx.query.read(),
        &value,
        props.label.as_deref(),
        props.keywords.as_deref(),
    );
    let item_id = ctx.roving.item_id(index);
    ctx.roving.register(index, item_id.clone(), is_disabled || !matches);
    let mut last_reg = use_hook(|| CopyValue::new(None::<(usize, String)>));
    let eff_val = value.clone();
    use_effect(use_reactive!(|(index, eff_val, is_disabled, matches)| {
        let prev = last_reg.peek().clone();
        if prev.as_ref().is_none_or(|(oi, ov)| *oi != index || ov != &eff_val) {
            last_reg.set(Some((index, eff_val.clone())));
        }
        if let Some((old_idx, old_val)) = prev
            && (old_idx != index || old_val != eff_val)
        {
            remove_visible_slot(ctx.visible_items, old_idx, &old_val);
        }
        sync_visible_slot(ctx.visible_items, index, &eff_val, is_disabled, matches);
    }));
    use_drop(move || {
        if let Some((reg_idx, reg_val)) = last_reg.try_write().ok().and_then(|mut g| g.take()) {
            remove_visible_slot(ctx.visible_items, reg_idx, &reg_val);
        }
    });
    let is_focused = ctx.roving.is_tab_stop(index);
    if !matches {
        return rsx! {};
    }
    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "option",
            tabindex: "-1",
            aria_selected: aria_bool(is_focused),
            disabled: is_disabled,
            "data-slot": "command-item",
            "data-selected": data_flag(is_focused),
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.roving.set_focused(index),
            onclick: move |_| {
                if !is_disabled {
                    ctx.on_select.peek().call(value.clone());
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual/semantic separator between command groups.
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    rsx! { div { role: "presentation", aria_hidden: "true", "data-slot": "command-separator", ..props.attributes } }
}
