//! Multi-select root component (`aria-multiselectable="true"`).

use std::rc::Rc;

use dioxus::prelude::*;

use super::context::{SelectBaseCtx, SelectValueCtx, fallback_label};
use super::root::use_select_pending_focus;
use crate::core::dom::TimeoutGuard;
use crate::core::{
    data_flag, use_controlled, use_escape_layer, use_outside_dismiss_when, use_roving_state,
    use_unique_id,
};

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
    /// Optional form field name rendering hidden inputs for submitted values.
    #[props(default)]
    pub name: Option<String>,
    /// Marks the hidden form input required when `name` is set.
    #[props(default = false)]
    pub required: bool,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Callback fired when selection changes.
    #[props(default)]
    pub on_value_change: Callback<Vec<T>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Trigger`] and popup elements.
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
    let trigger_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let popup_id = use_unique_id();
    let roving = use_roving_state(0);
    let pending_focus = use_signal(|| None::<bool>);
    let mut typeahead = use_signal(String::new);
    let mut typeahead_timer = use_hook(|| CopyValue::new(None::<TimeoutGuard>));

    use_select_pending_focus(open, roving, pending_focus);
    use_effect(move || {
        if !open() {
            if !typeahead.peek().is_empty() {
                typeahead.write().clear();
            }
            if let Ok(mut timer) = typeahead_timer.try_write() {
                *timer = None;
            }
        }
    });

    let controlled_vals = props.value;
    let is_controlled = use_memo(move || controlled_vals.read().is_some());
    use_effect(move || {
        if let Some(ext) = controlled_vals.cloned()
            && *selected.peek() != ext
        {
            let next_labels: Vec<String> = ext.iter().filter_map(fallback_label).collect();
            let clear_or_has_label = ext.is_empty() || !next_labels.is_empty();
            selected.set(ext);
            if clear_or_has_label {
                selected_labels.set(next_labels);
            }
        }
    });

    use_context_provider(|| SelectBaseCtx {
        open,
        set_open,
        multiple: true,
        disabled: props.disabled,
        trigger_id,
        trigger_mounted,
        popup_id,
        roving,
        pending_focus,
        selected_labels,
        item_labels,
        typeahead,
        typeahead_timer,
    });
    use_context_provider(|| SelectValueCtx {
        selected,
        is_controlled,
        multiple: true,
        on_change: props.on_value_change,
    });
    use_outside_dismiss_when(root_id, open, move || {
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
    let hidden_vals = selected_labels.read().clone();
    rsx! {
        div {
            id: "{rid}",
            "data-slot": "select",
            "data-multiple": "",
            "data-state": if open() { "open" } else { "closed" },
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            if let Some(name) = props.name {
                if hidden_vals.is_empty() {
                    input { r#type: "hidden", name: "{name}", value: "", required: props.required }
                } else {
                    for val in hidden_vals {
                        input { r#type: "hidden", name: "{name}", value: "{val}", required: props.required }
                    }
                }
            }
            {props.children}
        }
    }
}
