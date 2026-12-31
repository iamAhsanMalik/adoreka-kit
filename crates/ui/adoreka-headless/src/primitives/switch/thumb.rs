//! `Switch::Thumb` visual indicator mirroring [`super::Root`] state.

use dioxus::prelude::*;

use crate::core::merge_attributes;

use super::context::{SwitchContext, push_switch_data_attrs};

/// Props for [`Thumb`].
#[derive(Props, Clone, PartialEq)]
pub struct ThumbProps {
    /// Additional HTML attributes merged onto the `<span>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional content inside the thumb.
    #[props(default)]
    pub children: Element,
}

/// Moving thumb indicator inside [`super::Root`].
#[component]
pub fn Thumb(props: ThumbProps) -> Element {
    let ctx = use_context::<SwitchContext>();
    let mut base = vec![Attribute::new("data-slot", "switch-thumb", None, false)];
    push_switch_data_attrs(&mut base, (ctx.state)());
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        span {
            ..merged,
            {props.children}
        }
    }
}
