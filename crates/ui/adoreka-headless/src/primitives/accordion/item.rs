//! `Accordion::Item` container pairing a header and collapsible panel.

use dioxus::prelude::*;

use super::context::{AccordionChangeReason, AccordionContext, AccordionItemContext};
use super::data_attrs;
use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::{aria_bool, data_flag, merge_attributes, use_unique_id};

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Optional zero-based position inside [`super::Root`]; auto-assigned when omitted.
    #[props(default)]
    pub index: Option<usize>,
    /// Semantic unique key identifying this item; defaults to `index` when omitted.
    #[props(default, into)]
    pub value: Option<String>,
    /// Opens this item initially when uncontrolled.
    #[props(default)]
    pub default_open: bool,
    /// Disables user interaction for this item.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Backward-compatibility callback invoked when this item's open state changes.
    #[props(default)]
    pub on_change: Callback<bool>,
    /// Backward-compatibility callback invoked when this item's trigger is clicked.
    #[props(default)]
    pub on_trigger_click: Callback<()>,
    /// Fired when this item expands or collapses; call `details.cancel()` to veto.
    #[props(default)]
    pub on_open_change: Callback<(bool, ChangeEventDetails<AccordionChangeReason>)>,
    /// Additional HTML attributes merged onto the item `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Header`] and [`super::Panel`] elements.
    pub children: Element,
}

/// Groups an accordion header with its corresponding panel.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut root = use_context::<AccordionContext>();
    let trigger_id = use_unique_id();
    let panel_id = use_unique_id();
    let index = use_hook(|| props.index.unwrap_or_else(|| root.next_item_index()));
    let resolved = props.value.clone().unwrap_or_else(|| index.to_string());
    let mut value_sig = use_signal(|| resolved.clone());

    use_effect(use_reactive!(|(resolved,)| {
        if *value_sig.peek() != resolved {
            value_sig.set(resolved);
        }
    }));

    use_hook(move || {
        if props.default_open {
            root.init_default_open(&value_sig.peek());
        }
    });

    let item_ctx = AccordionItemContext {
        value: value_sig,
        index,
        disabled: props.disabled,
        trigger_id,
        panel_id,
        on_trigger_click: props.on_trigger_click,
        on_open_change: props.on_open_change,
    };
    use_context_provider(|| item_ctx);

    let is_open = item_ctx.is_open(&root);
    let is_disabled = item_ctx.is_disabled(&root);
    let mut prev_open = use_hook(|| CopyValue::new(is_open));
    let on_change = props.on_change;
    use_effect(use_reactive!(|(is_open,)| {
        if *prev_open.peek() != is_open {
            prev_open.set(is_open);
            on_change.call(is_open);
        }
    }));

    let mut base = vec![
        Attribute::new("data-slot", "accordion-item", None, false),
        Attribute::new("data-state", if is_open { "open" } else { "closed" }, None, false),
        Attribute::new(data_attrs::OPEN, aria_bool(is_open), None, false),
        Attribute::new(data_attrs::INDEX, index.to_string(), None, false),
    ];
    if let Some(closed) = data_flag(!is_open) {
        base.push(Attribute::new("data-closed", closed, None, false));
    }
    push_flag_attr(&mut base, data_attrs::DISABLED, is_disabled);
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div { ..merged, {props.children} }
    }
}
