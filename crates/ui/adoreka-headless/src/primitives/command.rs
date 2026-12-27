//! Accessible command palette / action menu primitives (`role="combobox"`, `role="listbox"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{RovingState, aria_bool, data_flag, use_roving_state, use_unique_id};

#[derive(Clone, Copy)]
struct CommandCtx {
    query: Signal<String>,
    roving: RovingState,
    list_id: Signal<String>,
    on_select: Callback<String>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Callback invoked when any command [`Item`] is selected.
    #[props(default)]
    pub on_select: Callback<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Input`], [`List`], and groups.
    pub children: Element,
}

/// Top-level command palette container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let query = use_signal(String::new);
    let roving = use_roving_state(0);
    let list_id = use_unique_id();
    use_context_provider(|| CommandCtx { query, roving, list_id, on_select: props.on_select });
    rsx! { div { "data-slot": "command", ..props.attributes, {props.children} } }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Placeholder text.
    #[props(default = "Type a command or search...".to_string())]
    pub placeholder: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Search input controlling command list highlight (`role="combobox"`).
#[component]
pub fn Input(props: InputProps) -> Element {
    let mut ctx = use_context::<CommandCtx>();
    let lid = ctx.list_id.read().clone();
    let val = ctx.query.read().clone();
    let active_desc = ctx.roving.item_id(*ctx.roving.focused_index.read());
    rsx! {
        input {
            r#type: "text",
            role: "combobox",
            aria_expanded: "true",
            aria_controls: "{lid}",
            aria_activedescendant: "{active_desc}",
            value: "{val}",
            placeholder: "{props.placeholder}",
            "data-slot": "command-input",
            oninput: move |evt| {
                ctx.query.set(evt.value());
                ctx.roving.set_focused(0);
            },
            onkeydown: move |evt: KeyboardEvent| {
                let cur = *ctx.roving.focused_index.peek();
                match evt.key() {
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        ctx.roving.focus_move(cur, 1, true);
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        ctx.roving.focus_move(cur, -1, true);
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
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child groups, items, and empty state.
    pub children: Element,
}

/// Command listbox container (`role="listbox"`).
#[component]
pub fn List(props: ListProps) -> Element {
    let ctx = use_context::<CommandCtx>();
    let lid = ctx.list_id.read().clone();
    rsx! {
        div {
            id: "{lid}",
            role: "listbox",
            "data-slot": "command-list",
            ..props.attributes,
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

/// Empty-state message when no commands match the filter.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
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
    let item_id = ctx.roving.item_id(props.index);
    ctx.roving.register(props.index, item_id.clone(), is_disabled);
    let is_focused = ctx.roving.is_tab_stop(props.index);
    let val = props.value.clone();
    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "option",
            aria_selected: aria_bool(is_focused),
            disabled: is_disabled,
            "data-slot": "command-item",
            "data-selected": data_flag(is_focused),
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.roving.set_focused(props.index),
            onclick: move |_| {
                if !is_disabled {
                    ctx.on_select.call(val.clone());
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
