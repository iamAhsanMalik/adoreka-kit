//! `Tabs::Root` container and shared state provider.

use dioxus::prelude::*;

use super::context::{TabsActivationDirection, TabsChangeReason, TabsContext};
use super::data_attrs;
use crate::core::events::ChangeEventDetails;
use crate::core::roving::{Orientation, use_roving_state};
use crate::core::{merge_attributes, use_controlled, use_unique_id};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled active tab value.
    #[props(default)]
    pub value: ReadSignal<Option<String>>,
    /// Initial active tab value for uncontrolled usage.
    #[props(default)]
    pub default_value: Option<String>,
    /// Callback invoked when the active tab changes.
    #[props(default)]
    pub on_value_change: Option<Callback<(String, ChangeEventDetails<TabsChangeReason>)>>,
    /// Tabs layout orientation (defaults to [`Orientation::Horizontal`]).
    #[props(default = ReadSignal::new(Signal::new(Orientation::Horizontal)))]
    pub orientation: ReadSignal<Orientation>,
    /// Additional global attributes merged onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child elements (`List` and `Panel`s).
    pub children: Element,
}

/// Headless root container for the `Tabs` compound primitive.
#[component]
pub fn Root(props: RootProps) -> Element {
    let base_id = use_unique_id();
    let controlled_prop = use_memo(move || (props.value)().map(Some));
    let (active_value, set_active_value) =
        use_controlled(controlled_prop.into(), props.default_value, Callback::new(|_| {}));

    let activation_direction = use_signal(TabsActivationDirection::default);
    let activate_on_focus = use_signal(|| false);
    let loop_focus = use_signal(|| true);
    let tabs = use_signal(Vec::new);
    let list_origin = use_signal(|| None);
    let active_tab_metrics = use_signal(|| None);
    let roving = use_roving_state(0);

    let context = TabsContext {
        active_value,
        set_active_value,
        orientation: props.orientation,
        activation_direction,
        activate_on_focus,
        loop_focus,
        tabs,
        list_origin,
        active_tab_metrics,
        roving,
        base_id,
        on_value_change: props.on_value_change,
    };
    use_context_provider(|| context);

    let orientation_attr = (props.orientation)().as_str();
    let direction_attr = context.activation_direction.read().as_str();
    let merged = merge_attributes(vec![
        vec![
            Attribute::new(data_attrs::ORIENTATION, orientation_attr, None, false),
            Attribute::new(data_attrs::ACTIVATION_DIRECTION, direction_attr, None, false),
        ],
        props.attributes,
    ]);

    rsx! {
        div { ..merged, {props.children} }
    }
}
