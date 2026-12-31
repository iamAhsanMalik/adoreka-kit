//! `Collapsible::Root` container and state provider.

use dioxus::prelude::*;

use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::{merge_attributes, use_controlled, use_unique_id};

use super::context::{CollapsibleChangeReason, CollapsibleContext};
use super::data_attrs;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled open state.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[props(default)]
    pub default_open: bool,
    /// Fired when open state changes; call `details.cancel()` to veto.
    #[props(default)]
    pub on_open_change: Callback<(bool, ChangeEventDetails<CollapsibleChangeReason>)>,
    /// Disables user interaction.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes merged onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Trigger`] and [`super::Panel`].
    pub children: Element,
}

/// Top-level collapsible container coordinating open state.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open_memo, set_open) =
        use_controlled(props.open, props.default_open, Callback::new(|_| {}));
    let panel_id = use_unique_id();
    let panel_mounted = use_signal(|| false);

    let on_open_change = props.on_open_change;
    let request_open_change =
        use_callback(move |(next, reason): (bool, CollapsibleChangeReason)| {
            let details = ChangeEventDetails::new(reason);
            on_open_change.call((next, details.clone()));
            if !details.is_canceled() {
                set_open.call(next);
            }
        });

    use_context_provider(|| CollapsibleContext {
        open: open_memo,
        disabled: props.disabled,
        panel_id,
        panel_mounted,
        request_open_change,
    });

    let is_open = open_memo();
    let mut base = vec![Attribute::new("data-slot", "collapsible", None, false)];
    push_flag_attr(&mut base, data_attrs::OPEN, is_open);
    push_flag_attr(&mut base, data_attrs::CLOSED, !is_open);
    push_flag_attr(&mut base, data_attrs::DISABLED, (props.disabled)());
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}
