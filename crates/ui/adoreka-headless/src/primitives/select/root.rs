//! Root, Multi, Trigger, Value, and Icon components for `select` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::{SelectBaseCtx, SelectValueCtx, fallback_label};
use crate::core::{
    RovingState, aria_bool, data_flag, use_controlled, use_escape_layer, use_outside_dismiss,
    use_roving_state, use_unique_id,
};

fn use_select_pending_focus(
    open: Memo<bool>,
    roving: RovingState,
    mut pending_focus: Signal<Option<bool>>,
) {
    use_effect(move || {
        let is_open = open();
        let pending = *pending_focus.read();
        if is_open && let Some(first) = pending {
            pending_focus.set(None);
            if first {
                roving.focus_first();
            } else {
                roving.focus_last();
            }
        }
    });
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps<T: Clone + PartialEq + 'static> {
    /// Controlled open state.
    pub open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Controlled selected value (`Some(Some(v))` or `Some(None)` to clear).
    #[props(default)]
    pub value: ReadSignal<Option<Option<T>>>,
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
    let init_val = props.value.cloned().unwrap_or(props.default_value);
    let initial_labels = init_val.as_ref().and_then(fallback_label).into_iter().collect();
    let mut selected = use_signal(|| init_val.into_iter().collect::<Vec<T>>());
    let mut selected_labels = use_signal(|| initial_labels);
    let item_labels = use_signal(Vec::new);
    let root_id = use_unique_id();
    let trigger_id = use_unique_id();
    let popup_id = use_unique_id();
    let roving = use_roving_state(0);
    let pending_focus = use_signal(|| None::<bool>);
    let typeahead = use_signal(String::new);

    use_select_pending_focus(open, roving, pending_focus);

    let controlled_val = props.value;
    use_effect(move || {
        if let Some(ext) = controlled_val.cloned() {
            let next_labels: Vec<String> =
                ext.as_ref().and_then(fallback_label).into_iter().collect();
            let next_vals: Vec<T> = ext.into_iter().collect();
            if *selected.peek() != next_vals {
                selected.set(next_vals);
                selected_labels.set(next_labels);
            }
        }
    });

    use_context_provider(|| SelectBaseCtx {
        open,
        set_open,
        multiple: false,
        disabled: props.disabled,
        trigger_id,
        popup_id,
        roving,
        pending_focus,
        selected_labels,
        item_labels,
        typeahead,
    });
    use_context_provider(|| SelectValueCtx {
        selected,
        multiple: false,
        on_change: props.on_value_change,
    });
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
    /// Controlled open state.
    pub open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Controlled selected values.
    #[props(default)]
    pub value: ReadSignal<Option<Vec<T>>>,
    /// Initial selected values.
    #[props(default)]
    pub default_value: Vec<T>,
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

/// Multi-select root container (`aria-multiselectable="true"`).
#[component]
pub fn Multi<T: Clone + PartialEq + 'static>(props: MultiProps<T>) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let init_vals = props.value.cloned().unwrap_or(props.default_value);
    let initial_labels: Vec<String> = init_vals.iter().filter_map(fallback_label).collect();
    let mut selected = use_signal(|| init_vals);
    let mut selected_labels = use_signal(|| initial_labels);
    let item_labels = use_signal(Vec::new);
    let root_id = use_unique_id();
    let trigger_id = use_unique_id();
    let popup_id = use_unique_id();
    let roving = use_roving_state(0);
    let pending_focus = use_signal(|| None::<bool>);
    let typeahead = use_signal(String::new);

    use_select_pending_focus(open, roving, pending_focus);

    let controlled_vals = props.value;
    use_effect(move || {
        if let Some(ext) = controlled_vals.cloned()
            && *selected.peek() != ext
        {
            let next_labels: Vec<String> = ext.iter().filter_map(fallback_label).collect();
            selected.set(ext);
            selected_labels.set(next_labels);
        }
    });

    use_context_provider(|| SelectBaseCtx {
        open,
        set_open,
        multiple: true,
        disabled: props.disabled,
        trigger_id,
        popup_id,
        roving,
        pending_focus,
        selected_labels,
        item_labels,
        typeahead,
    });
    use_context_provider(|| SelectValueCtx {
        selected,
        multiple: true,
        on_change: props.on_value_change,
    });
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
    let mut ctx = use_context::<SelectBaseCtx>();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)();
    let tid = ctx.trigger_id.read().clone();
    let pid = ctx.popup_id.read().clone();
    rsx! {
        button {
            id: "{tid}",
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
                if !is_disabled {
                    match evt.key() {
                        Key::Named(NamedKey::ArrowDown) => {
                            evt.prevent_default();
                            ctx.pending_focus.set(Some(true));
                            ctx.set_open.call(true);
                        }
                        Key::Named(NamedKey::ArrowUp) => {
                            evt.prevent_default();
                            ctx.pending_focus.set(Some(false));
                            ctx.set_open.call(true);
                        }
                        _ => {}
                    }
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
    let ctx = use_context::<SelectBaseCtx>();
    let labels = ctx.selected_labels.read();
    let label = if labels.is_empty() { props.placeholder.clone() } else { labels.join(", ") };
    rsx! {
        span {
            "data-slot": "select-value",
            "data-placeholder": data_flag(labels.is_empty()),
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
