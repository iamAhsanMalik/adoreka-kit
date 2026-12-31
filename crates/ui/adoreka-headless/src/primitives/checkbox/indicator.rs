//! `Checkbox::Indicator` component mirroring checkbox state via `data-*` flags.

use dioxus::prelude::*;

use super::context::{CheckboxContext, CheckboxState};
use super::data_attrs;
use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// When `true`, keeps the indicator element mounted even while unchecked.
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Extra global/HTML attributes forwarded onto the indicator `<span>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom icon or glyph rendered inside the indicator.
    #[props(default)]
    pub children: Element,
}

/// Visual indicator rendered inside [`super::Root`].
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let state = try_use_context::<CheckboxContext>()
        .map_or_else(CheckboxState::default, |ctx| (ctx.state)());

    if !state.should_mount_indicator((props.keep_mounted)()) {
        return rsx! {};
    }

    let mut base_attrs = Vec::with_capacity(6);
    push_flag_attr(&mut base_attrs, data_attrs::CHECKED, state.is_data_checked());
    push_flag_attr(&mut base_attrs, data_attrs::UNCHECKED, state.is_data_unchecked());
    push_flag_attr(&mut base_attrs, data_attrs::INDETERMINATE, state.indeterminate);
    push_flag_attr(&mut base_attrs, data_attrs::DISABLED, state.disabled);
    push_flag_attr(&mut base_attrs, data_attrs::READONLY, state.read_only);
    push_flag_attr(&mut base_attrs, data_attrs::REQUIRED, state.required);
    let merged_attrs = merge_attributes(vec![base_attrs, props.attributes]);

    rsx! {
        span { ..merged_attrs, {props.children} }
    }
}
