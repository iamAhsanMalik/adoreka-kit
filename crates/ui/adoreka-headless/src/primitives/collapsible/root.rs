//! Root container and state provider for `Collapsible`.

use dioxus::prelude::*;

use super::context::{CollapsibleChangeReason, CollapsibleContext};
use super::data_attrs;
use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::{merge_attributes, use_animated_open, use_controlled, use_unique_id};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled open state. When `Some(bool)`, the parent owns state updates.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,
    /// Initial open state for uncontrolled mode. Defaults to `false`.
    #[props(default)]
    pub default_open: bool,
    /// Called whenever the collapsible requests opening or closing.
    #[props(default)]
    pub on_open_change: Option<Callback<(bool, ChangeEventDetails<CollapsibleChangeReason>)>>,
    /// Whether the collapsible ignores user interaction.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML/ARIA/data attributes merged onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child elements (typically [`super::Trigger`] and [`super::Panel`]).
    pub children: Element,
}

/// Groups all parts of the collapsible and manages open/transition state.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open_memo, set_open) =
        use_controlled(props.open, props.default_open, Callback::new(|_| {}));
    let animated = use_animated_open(open_memo);
    let panel_id = use_unique_id();
    let panel_mounted = use_signal(|| false);

    let on_open_change = props.on_open_change;
    let request_open_change =
        use_callback(move |(next_open, reason): (bool, CollapsibleChangeReason)| {
            let details = ChangeEventDetails::new(reason);
            if let Some(handler) = on_open_change {
                handler.call((next_open, details.clone()));
            }
            if !details.is_canceled() {
                set_open.call(next_open);
            }
        });

    use_context_provider(|| CollapsibleContext {
        open: open_memo,
        disabled: props.disabled,
        animated,
        panel_id,
        panel_mounted,
        request_open_change,
    });

    let is_open = open_memo();
    let is_disabled = (props.disabled)();
    let is_ending = !is_open && animated.render();

    let mut base_attrs = Vec::with_capacity(4);
    push_flag_attr(&mut base_attrs, data_attrs::OPEN, is_open);
    push_flag_attr(&mut base_attrs, data_attrs::CLOSED, !is_open);
    push_flag_attr(&mut base_attrs, data_attrs::DISABLED, is_disabled);
    push_flag_attr(&mut base_attrs, data_attrs::ENDING_STYLE, is_ending);
    let merged = merge_attributes(vec![base_attrs, props.attributes]);

    rsx! {
        div { ..merged, {props.children} }
    }
}
