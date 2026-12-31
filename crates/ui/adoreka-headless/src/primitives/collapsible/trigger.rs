//! `Collapsible::Trigger` button toggling the associated [`super::Panel`].

use dioxus::prelude::*;

use crate::core::events::push_flag_attr;
use crate::core::{aria_bool, merge_attributes};

use super::context::CollapsibleContext;
use super::data_attrs;

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Per-trigger disabled flag combined with `Root.disabled`.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes merged onto the `<button>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label content.
    pub children: Element,
}

/// Native `<button type="button">` controlling [`super::Panel`].
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<CollapsibleContext>();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let controls = ((ctx.panel_mounted)() || is_open).then(|| ctx.panel_id.read().clone());

    let mut base = vec![Attribute::new("data-slot", "collapsible-trigger", None, false)];
    push_flag_attr(&mut base, data_attrs::PANEL_OPEN, is_open);
    push_flag_attr(&mut base, data_attrs::DISABLED, is_disabled);
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            aria_expanded: aria_bool(is_open),
            aria_controls: controls,
            onclick: move |_| ctx.toggle((props.disabled)()),
            ..merged,
            {props.children}
        }
    }
}
