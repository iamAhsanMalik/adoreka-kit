//! Root provider component for `primitives::collapsible`.

use dioxus::prelude::*;

use super::context::{CollapsibleChangeReason, CollapsibleContext, data_attrs};
use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::{merge_attributes, use_controlled, use_unique_id};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled open state.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    pub default_open: bool,
    /// Disables toggling when `true`.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Keeps the panel mounted in the DOM when collapsed.
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Fires whenever the open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Optional detailed change callback carrying the change reason.
    #[props(default)]
    pub on_open_change_details:
        Option<Callback<(bool, ChangeEventDetails<CollapsibleChangeReason>)>>,
    /// Optional custom element renderer receiving merged root attributes.
    #[props(default)]
    pub r#as: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional HTML attributes forwarded to the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child elements containing [`super::Trigger`] and [`super::Panel`].
    pub children: Element,
}

fn build_root_attrs(open: bool, disabled: bool, extra: Vec<Attribute>) -> Vec<Attribute> {
    let mut own = vec![
        Attribute::new("data-slot", "collapsible", None, false),
        Attribute::new("data-state", if open { "open" } else { "closed" }, None, false),
    ];
    push_flag_attr(&mut own, data_attrs::OPEN, open);
    push_flag_attr(&mut own, data_attrs::CLOSED, !open);
    push_flag_attr(&mut own, data_attrs::DISABLED, disabled);
    merge_attributes(vec![own, extra])
}

/// Coordinates open state and ARIA wiring for a collapsible region.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let generated_panel_id = use_unique_id("collapsible-panel");
    let panel_id = use_signal(move || generated_panel_id);

    use_context_provider(move || CollapsibleContext {
        open,
        set_open,
        disabled: props.disabled,
        keep_mounted: props.keep_mounted,
        panel_id,
        on_open_change_details: props.on_open_change_details,
    });

    let merged = build_root_attrs(open(), (props.disabled)(), props.attributes);
    if let Some(render) = props.r#as {
        return render.call(merged);
    }

    rsx! {
        div { ..merged, {props.children} }
    }
}
