//! Trigger button component for `primitives::collapsible`.

use dioxus::prelude::*;

use super::context::{CollapsibleChangeReason, CollapsibleContext, data_attrs};
use crate::core::events::push_flag_attr;
use crate::core::{aria_bool, merge_attributes};

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Disables this trigger independently of the root.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Optional custom element renderer receiving merged trigger attributes.
    #[props(default)]
    pub r#as: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional HTML attributes forwarded to the trigger button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label content.
    pub children: Element,
}

fn build_trigger_attrs(
    is_open: bool,
    is_disabled: bool,
    panel_id: String,
    extra: Vec<Attribute>,
) -> Vec<Attribute> {
    let mut own = vec![
        Attribute::new("data-slot", "collapsible-trigger", None, false),
        Attribute::new("data-state", if is_open { "open" } else { "closed" }, None, false),
        Attribute::new("aria-expanded", aria_bool(is_open), None, false),
        Attribute::new("aria-controls", panel_id, None, false),
    ];
    push_flag_attr(&mut own, data_attrs::PANEL_OPEN, is_open);
    push_flag_attr(&mut own, data_attrs::OPEN, is_open);
    push_flag_attr(&mut own, data_attrs::CLOSED, !is_open);
    push_flag_attr(&mut own, data_attrs::DISABLED, is_disabled);
    if is_disabled {
        own.push(Attribute::new("disabled", "", None, false));
    }
    merge_attributes(vec![own, extra])
}

/// Interactive button that toggles the parent [`super::Root`] open state.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<CollapsibleContext>();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let merged = build_trigger_attrs(is_open, is_disabled, (ctx.panel_id)(), props.attributes);

    if let Some(render) = props.r#as {
        return render.call(merged);
    }

    rsx! {
        button {
            r#type: "button",
            onclick: move |_| {
                if !is_disabled {
                    ctx.toggle(CollapsibleChangeReason::TriggerPress);
                }
            },
            ..merged,
            {props.children}
        }
    }
}
