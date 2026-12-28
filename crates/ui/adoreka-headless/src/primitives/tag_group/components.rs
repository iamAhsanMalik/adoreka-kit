//! Root, Multi, Label, and List components for `tag_group` primitives.

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::context::{TagGroupCtx, TagSelectionCtx};
use crate::core::attributes::use_sync_explicit_id;
use crate::core::{aria_bool, data_flag, use_roving_state, use_unique_id};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps<T: Clone + PartialEq + 'static = String> {
    /// Controlled selected tag value (`Some(None)` forces empty selection).
    #[props(default)]
    pub value: ReadSignal<Option<Option<T>>>,
    /// Initial selected tag value when uncontrolled.
    #[props(default)]
    pub default_value: Option<T>,
    /// Disables all tags in the group.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when selection changes.
    #[props(default)]
    pub on_value_change: Callback<Vec<T>>,
    /// Callback fired when a tag is removed.
    #[props(default)]
    pub on_remove: Callback<T>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Label`] and [`List`] elements.
    pub children: Element,
}

/// Single-select tag group container.
#[component]
pub fn Root<T: Clone + PartialEq + 'static>(props: RootProps<T>) -> Element {
    let label_id = use_unique_id();
    let has_label = use_signal(|| false);
    let roving = use_roving_state(0);
    let focused_index = roving.focused_index;
    let item_count = use_signal(|| 0usize);
    let initial = props.value.cloned().unwrap_or(props.default_value);
    let selected = use_signal(|| initial.into_iter().collect::<Vec<T>>());

    use_context_provider(|| TagGroupCtx {
        label_id,
        has_label,
        multiple: false,
        disabled: props.disabled,
        roving,
        focused_index,
        item_count,
    });
    let controlled_val = props.value;
    let controlled =
        use_memo(move || controlled_val.read().clone().map(|opt| opt.into_iter().collect()));
    use_context_provider(|| TagSelectionCtx {
        selected,
        controlled,
        multiple: false,
        on_change: props.on_value_change,
        on_remove: props.on_remove,
    });

    rsx! {
        div {
            "data-slot": "tag-group",
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Multi`].
#[derive(Props, Clone, PartialEq)]
pub struct MultiProps<T: Clone + PartialEq + 'static = String> {
    /// Controlled selected tag values.
    #[props(default)]
    pub values: ReadSignal<Option<Vec<T>>>,
    /// Initial selected tag values when uncontrolled.
    #[props(default)]
    pub default_value: Vec<T>,
    /// Disables all tags in the group.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when selection changes.
    #[props(default)]
    pub on_value_change: Callback<Vec<T>>,
    /// Callback fired when a tag is removed.
    #[props(default)]
    pub on_remove: Callback<T>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Label`] and [`List`] elements.
    pub children: Element,
}

/// Multi-select tag group container.
#[component]
pub fn Multi<T: Clone + PartialEq + 'static>(props: MultiProps<T>) -> Element {
    let label_id = use_unique_id();
    let has_label = use_signal(|| false);
    let roving = use_roving_state(0);
    let focused_index = roving.focused_index;
    let item_count = use_signal(|| 0usize);
    let selected = use_signal(|| props.values.cloned().unwrap_or(props.default_value));

    use_context_provider(|| TagGroupCtx {
        label_id,
        has_label,
        multiple: true,
        disabled: props.disabled,
        roving,
        focused_index,
        item_count,
    });
    let controlled_vals = props.values;
    let controlled = use_memo(move || controlled_vals.read().clone());
    use_context_provider(|| TagSelectionCtx {
        selected,
        controlled,
        multiple: true,
        on_change: props.on_value_change,
        on_remove: props.on_remove,
    });

    rsx! {
        div {
            "data-slot": "tag-group",
            "data-multiple": "",
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Label`].
#[derive(Props, Clone, PartialEq)]
pub struct LabelProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Group label text.
    pub children: Element,
}

/// Accessible label linked to the sibling [`List`] via `aria-labelledby`.
#[component]
pub fn Label(props: LabelProps) -> Element {
    let mut ctx = use_context::<TagGroupCtx>();
    use_sync_explicit_id(ctx.label_id, &props.attributes);
    use_effect(move || {
        if !*ctx.has_label.peek() {
            ctx.has_label.set(true);
        }
    });
    use_drop(move || {
        if let Ok(mut has) = ctx.has_label.try_write() {
            *has = false;
        }
    });
    let lid = ctx.label_id.read().clone();
    rsx! { span { id: "{lid}", "data-slot": "tag-group-label", ..props.attributes, {props.children} } }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Item`] and [`super::Empty`] elements.
    pub children: Element,
}

/// Tag list container exposing `role="grid"` so items may safely host remove buttons.
#[component]
pub fn List(props: ListProps) -> Element {
    let ctx = use_context::<TagGroupCtx>();
    let labelledby = (*ctx.has_label.read()).then(|| ctx.label_id.read().clone());
    rsx! {
        div {
            role: "grid",
            aria_colcount: "1",
            aria_labelledby: labelledby,
            aria_multiselectable: aria_bool(ctx.multiple),
            "data-slot": "tag-group-list",
            ..props.attributes,
            {props.children}
        }
    }
}
