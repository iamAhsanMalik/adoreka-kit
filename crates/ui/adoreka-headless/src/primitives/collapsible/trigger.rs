//! Trigger button that toggles the associated [`super::Panel`].

use dioxus::prelude::*;

use super::context::CollapsibleContext;
use super::data_attrs;
use crate::core::events::push_flag_attr;
use crate::core::{aria_bool, merge_attributes};

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Per-trigger disabled flag, combined with [`super::RootProps::disabled`].
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML/ARIA/data attributes merged onto the `<button>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger button label/content.
    pub children: Element,
}

/// Native `<button type="button">` that opens and closes the collapsible panel.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<CollapsibleContext>();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let controls = if (ctx.panel_mounted)() || is_open { Some((ctx.panel_id)()) } else { None };

    let mut base_attrs = Vec::with_capacity(2);
    push_flag_attr(&mut base_attrs, data_attrs::PANEL_OPEN, is_open);
    push_flag_attr(&mut base_attrs, data_attrs::DISABLED, is_disabled);
    let merged = merge_attributes(vec![base_attrs, props.attributes]);

    let on_click = move |_| {
        ctx.toggle((props.disabled)());
    };

    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            aria_expanded: aria_bool(is_open),
            aria_controls: controls,
            onclick: on_click,
            ..merged,
            {props.children}
        }
    }
}
