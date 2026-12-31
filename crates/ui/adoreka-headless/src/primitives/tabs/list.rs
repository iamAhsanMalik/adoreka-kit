//! Tab list container component for `primitives::tabs`.

use dioxus::prelude::*;

use super::context::{TabsContext, data_attrs};
use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Activates tabs automatically as keyboard focus moves across them.
    #[props(default)]
    pub activate_on_focus: ReadSignal<bool>,
    /// Additional HTML attributes forwarded to the `role="tablist"` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Tab`] buttons and optional [`super::Indicator`].
    pub children: Element,
}

/// Accessible `role="tablist"` container coordinating tab orientation and focus activation.
#[component]
pub fn List(props: ListProps) -> Element {
    let mut ctx = use_context::<TabsContext>();
    use_effect(move || {
        ctx.activate_on_focus.set((props.activate_on_focus)());
    });

    let orientation = ctx.resolved_orientation();
    let mut own = vec![
        Attribute::new("role", "tablist", None, false),
        Attribute::new("aria-orientation", orientation.as_str(), None, false),
        Attribute::new("data-slot", "tabs-list", None, false),
        Attribute::new(data_attrs::ORIENTATION, orientation.as_str(), None, false),
        Attribute::new(
            data_attrs::ACTIVATION_DIRECTION,
            (ctx.activation_direction)().as_str(),
            None,
            false,
        ),
    ];
    push_flag_attr(&mut own, data_attrs::DISABLED, (ctx.disabled)());
    let merged = merge_attributes(vec![own, props.attributes]);

    rsx! {
        div { ..merged, {props.children} }
    }
}
