//! Root provider component for `primitives::tabs`.

use dioxus::prelude::*;

use super::context::{ActivationDirection, TabsChangeReason, TabsContext, data_attrs};
use crate::core::Orientation;
use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::roving::use_roving_state;
use crate::core::{merge_attributes, use_controlled, use_unique_id};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled active tab value.
    #[props(default)]
    pub value: ReadSignal<Option<String>>,
    /// Initial active tab value when uncontrolled.
    #[props(default, into)]
    pub default_value: String,
    /// Legacy orientation toggle (`true` for horizontal, `false` for vertical).
    #[props(default = true)]
    pub horizontal: ReadSignal<bool>,
    /// Explicit orientation overriding `horizontal` when `Some`.
    #[props(default)]
    pub orientation: ReadSignal<Option<Orientation>>,
    /// Whether keyboard roving wraps from last tab back to first.
    #[props(default = true)]
    pub roving_loop: ReadSignal<bool>,
    /// Disables all tabs when `true`.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Fires whenever the active tab value changes.
    #[props(default)]
    pub on_value_change: Callback<String>,
    /// Optional detailed change callback carrying the change reason.
    #[props(default)]
    pub on_value_change_details: Option<Callback<(String, ChangeEventDetails<TabsChangeReason>)>>,
    /// Additional HTML attributes forwarded to the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child elements containing [`super::List`] and [`super::Panel`]s.
    pub children: Element,
}

fn build_root_attrs(
    orientation: Orientation,
    direction: ActivationDirection,
    disabled: bool,
    extra: Vec<Attribute>,
) -> Vec<Attribute> {
    let mut own = vec![
        Attribute::new("data-slot", "tabs", None, false),
        Attribute::new(data_attrs::ORIENTATION, orientation.as_str(), None, false),
        Attribute::new(data_attrs::ACTIVATION_DIRECTION, direction.as_str(), None, false),
    ];
    push_flag_attr(&mut own, data_attrs::DISABLED, disabled);
    merge_attributes(vec![own, extra])
}

/// Coordinates active tab state, roving focus, and ARIA wiring across tabs and panels.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (value, set_value) = use_controlled(props.value, props.default_value, props.on_value_change);
    let generated_id = use_unique_id("tabs");
    let base_id = use_signal(move || generated_id);
    let activate_on_focus = use_signal(|| false);
    let activation_direction = use_signal(|| ActivationDirection::None);
    let tabs = use_signal(Vec::new);
    let roving = use_roving_state(0);

    let ctx = use_context_provider(move || TabsContext {
        base_id,
        value,
        set_value,
        orientation: props.orientation,
        horizontal: props.horizontal,
        roving_loop: props.roving_loop,
        disabled: props.disabled,
        activate_on_focus,
        activation_direction,
        tabs,
        roving,
        on_value_change_details: props.on_value_change_details,
    });

    let merged = build_root_attrs(
        ctx.resolved_orientation(),
        (ctx.activation_direction)(),
        (props.disabled)(),
        props.attributes,
    );

    rsx! {
        div { ..merged, {props.children} }
    }
}
