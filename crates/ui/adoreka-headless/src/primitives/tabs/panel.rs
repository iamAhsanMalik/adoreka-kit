//! `Tabs::Panel` (`role="tabpanel"`) region with `keep_mounted` support.

use dioxus::prelude::*;

use super::context::use_tabs_context;
use super::data_attrs;
use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Unique value matching the associated [`super::Tab`].
    pub value: String,
    /// Keeps the panel mounted in the DOM when inactive (default: `false`).
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Additional global attributes merged onto the panel element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Panel contents.
    pub children: Element,
}

/// Renders an accessible `role="tabpanel"` linked to its matching [`super::Tab`].
#[component]
pub fn Panel(props: PanelProps) -> Element {
    let ctx = use_tabs_context();
    let is_active = ctx.is_active(&props.value);
    if !is_active && !(props.keep_mounted)() {
        return rsx! {};
    }

    let panel_id = ctx.panel_id(&props.value);
    let tab_id = ctx.tab_id(&props.value);
    let orientation_attr = (ctx.orientation)().as_str();
    let direction_attr = ctx.activation_direction.read().as_str();

    let mut attrs = vec![
        Attribute::new("id", panel_id, None, false),
        Attribute::new("role", "tabpanel", None, false),
        Attribute::new("aria-labelledby", tab_id, None, false),
        Attribute::new("tabindex", "0", None, false),
        Attribute::new(data_attrs::ORIENTATION, orientation_attr, None, false),
        Attribute::new(data_attrs::ACTIVATION_DIRECTION, direction_attr, None, false),
    ];
    push_flag_attr(&mut attrs, data_attrs::HIDDEN, !is_active);
    let merged = merge_attributes(vec![attrs, props.attributes]);

    rsx! {
        div {
            hidden: if is_active { None } else { Some("") },
            ..merged,
            {props.children}
        }
    }
}
