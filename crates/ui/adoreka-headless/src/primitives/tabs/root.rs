//! `Tabs::Root` container and shared state provider.

use dioxus::prelude::*;

use crate::core::events::ChangeEventDetails;
use crate::core::{Orientation, merge_attributes, use_controlled, use_roving_state, use_unique_id};

use super::context::{TabsActivationDirection, TabsChangeReason, TabsContext};
use super::data_attrs;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled active tab value.
    #[props(default)]
    pub value: ReadSignal<Option<String>>,
    /// Initial active tab value in uncontrolled mode.
    #[props(default)]
    pub default_value: Option<String>,
    /// Fired when active tab changes; call `details.cancel()` to veto.
    #[props(default)]
    pub on_value_change: Callback<(String, ChangeEventDetails<TabsChangeReason>)>,
    /// Layout orientation (Base UI default: `Horizontal`).
    #[props(default = ReadSignal::new(Signal::new(Orientation::Horizontal)))]
    pub orientation: ReadSignal<Orientation>,
    /// Additional HTML attributes merged onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::List`] and [`super::Panel`] elements.
    pub children: Element,
}

/// Top-level tabs container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let base_id = use_unique_id();
    let controlled = use_memo(move || (props.value)().map(Some));
    let (active_value, set_active) =
        use_controlled(controlled.into(), props.default_value.clone(), Callback::new(|_| {}));

    let ctx = TabsContext {
        active_value,
        set_active,
        orientation: props.orientation,
        activation_direction: use_signal(TabsActivationDirection::default),
        activate_on_focus: use_signal(|| false),
        loop_focus: use_signal(|| true),
        tabs: use_signal(Vec::new),
        list_origin: use_signal(|| None),
        active_tab_metrics: use_signal(|| None),
        roving: use_roving_state(0),
        base_id,
        on_value_change: props.on_value_change,
    };
    use_context_provider(|| ctx);

    let base = vec![
        Attribute::new("data-slot", "tabs", None, false),
        Attribute::new(data_attrs::ORIENTATION, (props.orientation)().as_str(), None, false),
        Attribute::new(
            data_attrs::ACTIVATION_DIRECTION,
            ctx.activation_direction.read().as_str(),
            None,
            false,
        ),
    ];
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}
