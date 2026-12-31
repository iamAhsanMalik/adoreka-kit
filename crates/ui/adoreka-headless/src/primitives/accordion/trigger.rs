//! `Accordion::Trigger` button toggling the parent [`super::Item`].

use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::events::push_flag_attr;
use crate::core::{aria_bool, merge_attributes};

use super::context::{AccordionChangeReason, AccordionContext, AccordionItemContext};
use super::data_attrs;

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes merged onto the `<button>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label content.
    pub children: Element,
}

/// Native `<button type="button">` controlling the associated [`super::Panel`].
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let root = use_context::<AccordionContext>();
    let item = use_context::<AccordionItemContext>();
    use_sync_explicit_id(item.trigger_id, &props.attributes);

    let is_open = item.is_open(&root);
    let is_disabled = item.is_disabled(&root);
    let tid = item.trigger_id.read().clone();
    let cid = item.panel_id.read().clone();

    let mut base = vec![
        Attribute::new("id", tid, None, false),
        Attribute::new("data-slot", "accordion-trigger", None, false),
        Attribute::new(data_attrs::INDEX, item.index.to_string(), None, false),
    ];
    push_flag_attr(&mut base, data_attrs::PANEL_OPEN, is_open);
    push_flag_attr(&mut base, data_attrs::DISABLED, is_disabled);
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            aria_expanded: aria_bool(is_open),
            aria_controls: "{cid}",
            onclick: move |_| {
                let val = item.value.peek().clone();
                root.toggle_item(
                    &val,
                    (item.disabled)(),
                    AccordionChangeReason::TriggerPress,
                    item.on_open_change,
                );
            },
            ..merged,
            {props.children}
        }
    }
}
