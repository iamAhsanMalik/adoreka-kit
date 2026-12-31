//! `Switch::Thumb` component reflecting parent [`SwitchCtx`] state.

use dioxus::prelude::*;

use super::context::SwitchCtx;
use super::root::push_state_data_attrs;
use crate::core::merge_attributes;

/// Moving visual indicator inside [`super::Root`].
#[component]
pub fn Thumb(
    /// Additional attributes merged onto the thumb element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Optional content rendered inside the thumb.
    #[props(default)]
    children: Element,
) -> Element {
    let ctx = use_context::<SwitchCtx>();
    let state = (ctx.state)();

    let mut base_attrs = Vec::with_capacity(5);
    push_state_data_attrs(&mut base_attrs, state);
    let merged_attrs = merge_attributes(vec![base_attrs, attributes]);

    rsx! {
        span { ..merged_attrs, {children} }
    }
}
