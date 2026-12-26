//! Compound RSX components for `search_field` primitives.

use dioxus::prelude::*;

use super::context::{FilterPosition, IconPosition, ScopeStyle, SearchFieldCtx};
use crate::core::{aria_bool, data_flag, use_controlled, use_unique_id};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled query text.
    pub value: ReadSignal<Option<String>>,
    /// Default query text when uncontrolled.
    #[props(default)]
    pub default_value: String,
    /// Filter control placement token.
    #[props(default)]
    pub filter_position: FilterPosition,
    /// Icon placement token.
    #[props(default)]
    pub icon_position: IconPosition,
    /// Scope presentation token.
    #[props(default)]
    pub scope_style: ScopeStyle,
    /// Disables the search field.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when the query changes.
    #[props(default)]
    pub on_value_change: Callback<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child search field parts.
    pub children: Element,
}

/// Top-level search field container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (query, set_query) =
        use_controlled(props.value, props.default_value, props.on_value_change);
    let open = use_signal(|| false);
    let list_id = use_unique_id();
    use_context_provider(|| SearchFieldCtx {
        query,
        set_query,
        open,
        disabled: props.disabled,
        list_id,
    });

    rsx! {
        div {
            "data-slot": "search-field",
            "data-filter-position": props.filter_position.as_str(),
            "data-icon-position": props.icon_position.as_str(),
            "data-scope-style": props.scope_style.as_str(),
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Control`].
#[derive(Props, Clone, PartialEq)]
pub struct ControlProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Inner search bar elements.
    pub children: Element,
}

/// Input row grouping wrapper.
#[component]
pub fn Control(props: ControlProps) -> Element {
    rsx! { div { "data-slot": "search-field-control", ..props.attributes, {props.children} } }
}

/// Props for [`Scope`].
#[derive(Props, Clone, PartialEq)]
pub struct ScopeProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Scope label content.
    pub children: Element,
}

/// Inline scope badge/selector slot.
#[component]
pub fn Scope(props: ScopeProps) -> Element {
    rsx! { span { "data-slot": "search-field-scope", ..props.attributes, {props.children} } }
}

/// Props for [`ScopeCombobox`].
#[derive(Props, Clone, PartialEq)]
pub struct ScopeComboboxProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Embedded scope selector content.
    pub children: Element,
}

/// Wrapper for an interactive scope selector inside [`Control`].
#[component]
pub fn ScopeCombobox(props: ScopeComboboxProps) -> Element {
    rsx! { div { "data-slot": "search-field-scope-combobox", ..props.attributes, {props.children} } }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Placeholder text.
    #[props(default = "Search...".to_string())]
    pub placeholder: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Search text input (`type="search"`, `role="combobox"`).
#[component]
pub fn Input(props: InputProps) -> Element {
    let mut ctx = use_context::<SearchFieldCtx>();
    let val = ctx.query.read().clone();
    let is_open = *ctx.open.read();
    let lid = ctx.list_id.read().clone();
    rsx! {
        input {
            r#type: "search",
            role: "combobox",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{lid}",
            value: "{val}",
            placeholder: "{props.placeholder}",
            disabled: (ctx.disabled)(),
            "data-slot": "search-field-input",
            onfocus: move |_| ctx.open.set(true),
            oninput: move |evt| {
                ctx.set_query.call(evt.value());
                ctx.open.set(true);
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Clear`].
#[derive(Props, Clone, PartialEq)]
pub struct ClearProps {
    /// Accessible button label.
    #[props(default = "Clear search".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon or label.
    #[props(default)]
    pub children: Element,
}

/// Native button clearing the active search query.
#[component]
pub fn Clear(props: ClearProps) -> Element {
    let ctx = use_context::<SearchFieldCtx>();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            disabled: (ctx.disabled)(),
            "data-slot": "search-field-clear",
            onclick: move |_| ctx.set_query.call(String::new()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Spinner`].
#[derive(Props, Clone, PartialEq)]
pub struct SpinnerProps {
    /// Accessible status label.
    #[props(default = "Searching".to_string())]
    pub label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Loading status indicator (`role="status"`).
#[component]
pub fn Spinner(props: SpinnerProps) -> Element {
    rsx! {
        span {
            role: "status",
            aria_label: "{props.label}",
            "data-slot": "search-field-spinner",
            ..props.attributes,
        }
    }
}

/// Props for [`Shortcut`].
#[derive(Props, Clone, PartialEq)]
pub struct ShortcutProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Keycap content.
    pub children: Element,
}

/// Keyboard shortcut hint (`<kbd>`).
#[component]
pub fn Shortcut(props: ShortcutProps) -> Element {
    rsx! { kbd { "data-slot": "search-field-shortcut", ..props.attributes, {props.children} } }
}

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
    let ctx = use_context::<SearchFieldCtx>();
    let lid = ctx.list_id.read().clone();
    rsx! {
        div {
            id: "{lid}",
            role: "listbox",
            "data-slot": "search-field-dropdown",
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
    let val = props.value.clone();
    rsx! {
        button {
            r#type: "button",
            role: "option",
            "data-slot": "search-field-option",
            onclick: move |_| {
                ctx.set_query.call(val.clone());
                props.on_select.call(val.clone());
                ctx.open.set(false);
            },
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

/// Message shown when no search suggestions match.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    rsx! { div { "data-slot": "search-field-empty", ..props.attributes, {props.children} } }
}
