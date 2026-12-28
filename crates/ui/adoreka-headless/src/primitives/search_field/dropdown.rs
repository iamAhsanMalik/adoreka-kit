//! Suggestion listbox, groups, options, and empty state for `search_field`.

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::context::{SearchFieldCtx, SearchOptionEntry};
use crate::core::attributes::use_sync_explicit_id;
use crate::core::{aria_bool, data_flag, merge_attributes, use_unique_id};

/// Props for [`Dropdown`].
#[derive(Props, Clone, PartialEq)]
pub struct DropdownProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Suggestion groups and options.
    pub children: Element,
}

/// Search suggestion listbox (`role="listbox"`).
#[component]
pub fn Dropdown(props: DropdownProps) -> Element {
    let mut ctx = use_context::<SearchFieldCtx>();
    let mut registered = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        if !*registered.peek() {
            registered.set(true);
            let next = ctx.dropdown_count.peek().saturating_add(1);
            ctx.dropdown_count.set(next);
        }
    });
    use_drop(move || {
        if registered.try_peek().is_ok_and(|v| *v)
            && let Ok(mut reg) = registered.try_write()
        {
            *reg = false;
            if let Ok(mut count) = ctx.dropdown_count.try_write() {
                *count = count.saturating_sub(1);
            }
        }
    });
    let lid = ctx.list_id.read().clone();
    let is_open = *ctx.open.read();
    rsx! {
        div {
            id: "{lid}",
            role: "listbox",
            hidden: !is_open,
            "data-slot": "search-field-dropdown",
            "data-state": if is_open { "open" } else { "closed" },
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
    /// Group label and option items.
    pub children: Element,
}

/// Logical suggestion group (`role="group"`).
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! { div { role: "group", "data-slot": "search-field-group", ..props.attributes, {props.children} } }
}

/// Props for [`GroupLabel`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupLabelProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Heading text.
    pub children: Element,
}

/// Non-interactive heading for a [`Group`].
#[component]
pub fn GroupLabel(props: GroupLabelProps) -> Element {
    rsx! { div { "data-slot": "search-field-group-label", ..props.attributes, {props.children} } }
}

/// Props for [`OptionItem`].
#[derive(Props, Clone, PartialEq)]
pub struct OptionProps {
    /// Suggestion value emitted on select.
    pub value: String,
    /// Callback invoked when the option is selected.
    #[props(default)]
    pub on_select: Callback<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Option display content.
    pub children: Element,
}

/// Selectable suggestion option (`role="option"`).
#[component]
pub fn OptionItem(props: OptionProps) -> Element {
    let mut ctx = use_context::<SearchFieldCtx>();
    let opt_id = use_unique_id();
    use_sync_explicit_id(opt_id, &props.attributes);
    let val = props.value.clone();
    let val_sync = props.value.clone();
    let on_select = props.on_select;
    let mut registered_id = use_hook(|| CopyValue::new(None::<String>));
    let order = use_hook(|| ctx.alloc_order());

    use_effect(use_reactive!(|(val_sync, on_select)| {
        let oid = opt_id.read().clone();
        let entry = SearchOptionEntry { id: oid.clone(), order, value: val_sync, on_select };
        let prev = registered_id.peek().clone();
        if prev.as_deref() != Some(oid.as_str()) {
            registered_id.set(Some(oid.clone()));
        }
        let mut list = ctx.options.write();
        if let Some(old_id) = prev
            && old_id != oid
        {
            list.retain(|e| e.id != old_id);
        }
        if let Some(existing) = list.iter_mut().find(|e| e.id == oid) {
            if *existing != entry {
                *existing = entry;
            }
        } else {
            list.push(entry);
        }
        list.sort_by_key(|e| e.order);
    }));

    use_drop(move || {
        if let Some(old_id) = registered_id.try_write().ok().and_then(|mut g| g.take())
            && let Ok(mut list) = ctx.options.try_write()
        {
            list.retain(|e| e.id != old_id);
            let len = list.len();
            if let Ok(mut active) = ctx.active_index.try_write()
                && active.is_some_and(|idx| idx >= len)
            {
                *active = None;
            }
        }
    });

    let oid = opt_id.read().clone();
    let is_active = *ctx.open.read()
        && ctx
            .active_index
            .read()
            .and_then(|idx| ctx.options.read().get(idx).map(|e| e.id == oid))
            .unwrap_or(false);
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", oid, None, false)], props.attributes]);

    rsx! {
        button {
            r#type: "button",
            role: "option",
            tabindex: "-1",
            aria_selected: aria_bool(is_active),
            "data-slot": "search-field-option",
            "data-highlighted": data_flag(is_active),
            onclick: move |_| {
                ctx.set_query.call(val.clone());
                on_select.call(val.clone());
                ctx.close();
                ctx.focus_input();
            },
            ..merged,
            {props.children}
        }
    }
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

/// Message shown when no search suggestions match.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    rsx! { div { "data-slot": "search-field-empty", ..props.attributes, {props.children} } }
}
