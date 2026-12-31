//! Visual indicator subpart for `primitives::checkbox`.

use dioxus::prelude::*;

use super::context::{CheckboxContext, CheckboxState, data_attrs};
use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Keeps the indicator mounted in the DOM even when unchecked.
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Additional HTML attributes forwarded to the indicator element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom checkmark or indeterminate icon content.
    #[props(default)]
    pub children: Element,
}

/// Renders visual check or indeterminate marks based on the parent [`super::Root`] state.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<CheckboxContext>();
    let snapshot = (ctx.snapshot)();
    let visible = snapshot.state != CheckboxState::Unchecked;
    if !visible && !(props.keep_mounted)() {
        return rsx! {};
    }

    let mut own = vec![
        Attribute::new("data-slot", "checkbox-indicator", None, false),
        Attribute::new("data-state", snapshot.state.as_state(), None, false),
    ];
    push_flag_attr(&mut own, data_attrs::CHECKED, snapshot.state.is_checked());
    push_flag_attr(&mut own, data_attrs::UNCHECKED, snapshot.state == CheckboxState::Unchecked);
    push_flag_attr(&mut own, data_attrs::INDETERMINATE, snapshot.state.is_indeterminate());
    push_flag_attr(&mut own, data_attrs::DISABLED, snapshot.disabled);
    push_flag_attr(&mut own, data_attrs::READONLY, snapshot.read_only);
    push_flag_attr(&mut own, data_attrs::REQUIRED, snapshot.required);
    let merged = merge_attributes(vec![own, props.attributes]);

    rsx! {
        span { ..merged, {props.children} }
    }
}
