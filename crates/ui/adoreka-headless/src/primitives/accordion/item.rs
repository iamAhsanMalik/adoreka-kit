//! `Accordion::Item` container pairing a header and collapsible panel.

use dioxus::prelude::*;

use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::{merge_attributes, use_unique_id};

use super::context::{AccordionChangeReason, AccordionContext, AccordionItemContext};
use super::data_attrs;

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Semantic unique key identifying this item; auto-generated via `use_unique_id` when omitted.
    #[props(default)]
    pub value: Option<String>,
    /// Disables user interaction for this item.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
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
    let generated_val = use_unique_id();
    let trigger_id = use_unique_id();
    let panel_id = use_unique_id();
    let index = use_hook(|| root.next_item_index());

    let resolved = props.value.clone().unwrap_or_else(|| generated_val.peek().clone());
    let mut value_sig = use_signal(|| resolved.clone());
    use_effect(use_reactive!(|(resolved,)| {
        if *value_sig.peek() != resolved {
            value_sig.set(resolved);
        }
    }));

    let item_ctx = AccordionItemContext {
        value: value_sig,
        index,
        disabled: props.disabled,
        trigger_id,
        panel_id,
        on_open_change: props.on_open_change,
    };
    use_context_provider(|| item_ctx);

    let mut base = vec![
        Attribute::new("data-slot", "accordion-item", None, false),
        Attribute::new(data_attrs::INDEX, index.to_string(), None, false),
    ];
    push_flag_attr(&mut base, data_attrs::OPEN, item_ctx.is_open(&root));
    push_flag_attr(&mut base, data_attrs::DISABLED, item_ctx.is_disabled(&root));
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}
