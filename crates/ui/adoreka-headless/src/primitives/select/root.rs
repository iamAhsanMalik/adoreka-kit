//! Root, Multi, Trigger, Value, and Icon components for `select` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::SelectCtx;
use crate::core::{
    aria_bool, data_flag, use_controlled, use_global_escape_listener, use_outside_dismiss,
    use_unique_id,
};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps<T: Clone + PartialEq + 'static> {
    /// Controlled open state.
    pub open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Initial selected value.
    #[props(default)]
    pub default_value: Option<T>,
    /// Disables the select control.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Callback fired when selection changes.
    #[props(default)]
    pub on_value_change: Callback<Vec<T>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and popup elements.
    pub children: Element,
}

/// Single-select root container coordinating trigger, listbox popup, and dismiss listeners.
#[component]
pub fn Root<T: Clone + PartialEq + 'static>(props: RootProps<T>) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let selected = use_signal(|| props.default_value.into_iter().collect::<Vec<T>>());
    let root_id = use_unique_id();
    let popup_id = use_unique_id();
    let focused_index = use_signal(|| 0usize);
    let item_count = use_signal(|| 0usize);
    let typeahead = use_signal(String::new);

    use_context_provider(|| SelectCtx {
        open,
        set_open,
        selected,
        multiple: false,
        disabled: props.disabled,
        popup_id,
        focused_index,
        item_count,
        typeahead,
        on_change: props.on_value_change,
    });
    use_outside_dismiss(root_id, move || {
        if open() {
            set_open.call(false);
        }
    });
    use_global_escape_listener(move || {
        if open() {
            set_open.call(false);
        }
    });

    let rid = root_id.read().clone();
    rsx! {
        div {
            id: "{rid}",
            "data-slot": "select",
            "data-state": if open() { "open" } else { "closed" },
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Multi`].
#[derive(Props, Clone, PartialEq)]
pub struct MultiProps<T: Clone + PartialEq + 'static> {
    /// Initial selected values.
    #[props(default)]
    pub default_value: Vec<T>,
    /// Disables the select control.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when selection changes.
    #[props(default)]
    pub on_value_change: Callback<Vec<T>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and popup elements.
    pub children: Element,
}

/// Multi-select root container (`aria-multiselectable="true"`).
#[component]
pub fn Multi<T: Clone + PartialEq + 'static>(props: MultiProps<T>) -> Element {
    let (open, set_open) =
        use_controlled(ReadSignal::new(use_signal(|| None)), false, Callback::default());
    let selected = use_signal(|| props.default_value);
    let root_id = use_unique_id();
    let popup_id = use_unique_id();
    let focused_index = use_signal(|| 0usize);
    let item_count = use_signal(|| 0usize);
    let typeahead = use_signal(String::new);

    use_context_provider(|| SelectCtx {
        open,
        set_open,
        selected,
        multiple: true,
        disabled: props.disabled,
        popup_id,
        focused_index,
        item_count,
        typeahead,
        on_change: props.on_value_change,
    });
    use_outside_dismiss(root_id, move || {
        if open() {
            set_open.call(false);
        }
    });
    use_global_escape_listener(move || {
        if open() {
            set_open.call(false);
        }
    });

    let rid = root_id.read().clone();
    rsx! {
        div {
            id: "{rid}",
            "data-slot": "select",
            "data-multiple": "",
            "data-state": if open() { "open" } else { "closed" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger content (typically [`Value`] and [`Icon`]).
    pub children: Element,
}

/// Combobox trigger button (`role="combobox"`, `aria-haspopup="listbox"`).
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<SelectCtx<String>>();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)();
    let pid = ctx.popup_id.read().clone();
    rsx! {
        button {
            r#type: "button",
            role: "combobox",
            aria_haspopup: "listbox",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            disabled: is_disabled,
            "data-slot": "select-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onclick: move |_| {
                if !is_disabled {
                    ctx.set_open.call(!(ctx.open)());
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if matches!(evt.key(), Key::Named(NamedKey::ArrowDown | NamedKey::ArrowUp))
                    && !is_disabled
                {
                    evt.prevent_default();
                    ctx.set_open.call(true);
                    ctx.focused_index.set(0);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Value`].
#[derive(Props, Clone, PartialEq)]
pub struct ValueProps {
    /// Placeholder text displayed when no option is selected.
    #[props(default = "Select...".to_string())]
    pub placeholder: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Displays the currently selected value summary or placeholder text.
#[component]
pub fn Value(props: ValueProps) -> Element {
    let ctx = use_context::<SelectCtx<String>>();
    let vals = ctx.selected.read();
    let label = if vals.is_empty() { props.placeholder.clone() } else { vals.join(", ") };
    rsx! {
        span {
            "data-slot": "select-value",
            "data-placeholder": data_flag(vals.is_empty()),
            ..props.attributes,
            "{label}"
        }
    }
}

/// Props for [`Icon`].
#[derive(Props, Clone, PartialEq)]
pub struct IconProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Chevron or icon content.
    pub children: Element,
}

/// Decorative indicator icon inside [`Trigger`].
#[component]
pub fn Icon(props: IconProps) -> Element {
    rsx! { span { aria_hidden: "true", "data-slot": "select-icon", ..props.attributes, {props.children} } }
}
