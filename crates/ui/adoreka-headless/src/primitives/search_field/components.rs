//! Input control and shell RSX components for `search_field` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::{FilterPosition, IconPosition, ScopeStyle, SearchFieldCtx};
use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    aria_bool, data_flag, merge_attributes, use_controlled, use_escape_layer,
    use_outside_dismiss_when, use_unique_id,
};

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
    let root_id = use_unique_id();
    use_sync_explicit_id(root_id, &props.attributes);
    let open = use_signal(|| false);
    let list_id = use_unique_id();
    let input_id = use_unique_id();
    let input_mounted = use_hook(|| CopyValue::new(None));
    let dropdown_count = use_signal(|| 0usize);
    let active_index = use_signal(|| None::<usize>);
    let next_order = use_hook(|| CopyValue::new(0usize));
    let options = use_signal(Vec::new);
    let ctx = SearchFieldCtx {
        query,
        set_query,
        open,
        disabled: props.disabled,
        list_id,
        input_id,
        input_mounted,
        dropdown_count,
        active_index,
        next_order,
        options,
    };
    use_context_provider(|| ctx);
    use_escape_layer(open, move || ctx.close());
    use_outside_dismiss_when(root_id, open, move || ctx.close());

    let rid = root_id.read().clone();
    let is_open = *open.read();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", rid, None, false)], props.attributes]);

    rsx! {
        div {
            "data-slot": "search-field",
            "data-open": data_flag(is_open),
            "data-filter-position": props.filter_position.as_str(),
            "data-icon-position": props.icon_position.as_str(),
            "data-scope-style": props.scope_style.as_str(),
            "data-disabled": data_flag((props.disabled)()),
            ..merged,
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

fn handle_input_keydown(mut ctx: SearchFieldCtx, evt: &KeyboardEvent) {
    if (ctx.disabled)() {
        return;
    }
    let count = ctx.options.peek().len();
    match evt.key() {
        Key::Named(NamedKey::ArrowDown) => {
            evt.prevent_default();
            if !*ctx.open.peek() {
                ctx.open.set(true);
            }
            if count > 0 {
                let next = ctx.active_index.peek().map_or(0, |i| (i + 1) % count);
                ctx.active_index.set(Some(next));
            }
        }
        Key::Named(NamedKey::ArrowUp) => {
            evt.prevent_default();
            if !*ctx.open.peek() {
                ctx.open.set(true);
            }
            if count > 0 {
                let next =
                    ctx.active_index.peek().and_then(|i| i.checked_sub(1)).unwrap_or(count - 1);
                ctx.active_index.set(Some(next));
            }
        }
        Key::Named(NamedKey::Enter) => {
            if *ctx.open.peek()
                && let Some(idx) = *ctx.active_index.peek()
                && let Some(entry) = ctx.options.peek().get(idx).cloned()
            {
                evt.prevent_default();
                ctx.set_query.call(entry.value.clone());
                entry.on_select.call(entry.value);
                ctx.close();
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        Key::Named(NamedKey::Escape) if *ctx.open.peek() => {
            evt.prevent_default();
            ctx.close();
        }
        _ => {}
    }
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
    use_sync_explicit_id(ctx.input_id, &props.attributes);
    let val = ctx.query.read().clone();
    let has_dropdown = *ctx.dropdown_count.read() > 0;
    let is_open = *ctx.open.read() && has_dropdown;
    let lid = ctx.list_id.read().clone();
    let iid = ctx.input_id.read().clone();
    let active_desc = ctx.active_option_id();
    let is_disabled = (ctx.disabled)();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", iid, None, false)], props.attributes]);
    rsx! {
        input {
            r#type: "search",
            role: "combobox",
            aria_autocomplete: "list",
            aria_expanded: aria_bool(is_open),
            aria_controls: is_open.then_some(lid),
            aria_activedescendant: active_desc,
            value: "{val}",
            placeholder: "{props.placeholder}",
            disabled: is_disabled,
            "data-slot": "search-field-input",
            onmounted: move |evt| ctx.register_input_mounted(evt.data()),
            onfocus: move |_| {
                if !(ctx.disabled)() {
                    ctx.open.set(true);
                }
            },
            oninput: move |evt| {
                if !(ctx.disabled)() {
                    ctx.set_query.call(evt.value());
                    ctx.open.set(true);
                    ctx.active_index.set(None);
                }
            },
            onkeydown: move |evt: KeyboardEvent| handle_input_keydown(ctx, &evt),
            ..merged,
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
    let mut ctx = use_context::<SearchFieldCtx>();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            disabled: (ctx.disabled)(),
            "data-slot": "search-field-clear",
            onclick: move |_| {
                if !(ctx.disabled)() {
                    ctx.set_query.call(String::new());
                    ctx.active_index.set(None);
                    ctx.focus_input();
                }
            },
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
