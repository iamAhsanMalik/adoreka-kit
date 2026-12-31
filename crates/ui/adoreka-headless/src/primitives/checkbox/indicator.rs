//! `Checkbox::Indicator` mirroring tri-state `data-*` flags with `keep_mounted`.

use dioxus::prelude::*;

use crate::core::merge_attributes;

use super::context::{CheckboxContext, CheckboxState, push_checkbox_data_attrs};

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Keeps the indicator mounted when unchecked (default `false`).
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Additional HTML attributes merged onto the `<span>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Custom check/minus icon content.
    #[props(default)]
    pub children: Element,
}

/// Visual indicator inside [`super::Root`].
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let state = try_use_context::<CheckboxContext>()
        .map_or_else(CheckboxState::default, |ctx| (ctx.state)());
    if !state.should_mount_indicator((props.keep_mounted)()) {
        return rsx! {};
    }

    let mut base = vec![Attribute::new("data-slot", "checkbox-indicator", None, false)];
    push_checkbox_data_attrs(&mut base, state, false);
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        span {
            ..merged,
            {props.children}
        }
    }
}
