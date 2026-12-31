//! Visual thumb indicator component for `primitives::switch`.

use dioxus::prelude::*;

use super::context::{SwitchContext, data_attrs};
use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;

/// Props for [`Thumb`].
#[derive(Props, Clone, PartialEq)]
pub struct ThumbProps {
    /// Additional HTML attributes forwarded to the thumb element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional child content inside the thumb.
    #[props(default)]
    pub children: Element,
}

/// Decorative thumb element reflecting the parent [`super::Root`] state via data attributes.
#[component]
pub fn Thumb(props: ThumbProps) -> Element {
    let ctx = use_context::<SwitchContext>();
    let state = (ctx.state)();
    let mut own = vec![
        Attribute::new("data-slot", "switch-thumb", None, false),
        Attribute::new("data-state", state.data_state(), None, false),
    ];
    push_flag_attr(&mut own, data_attrs::CHECKED, state.checked);
    push_flag_attr(&mut own, data_attrs::UNCHECKED, !state.checked);
    push_flag_attr(&mut own, data_attrs::DISABLED, state.disabled);
    push_flag_attr(&mut own, data_attrs::READONLY, state.read_only);
    push_flag_attr(&mut own, data_attrs::REQUIRED, state.required);
    let merged = merge_attributes(vec![own, props.attributes]);

    rsx! {
        span { ..merged, {props.children} }
    }
}
