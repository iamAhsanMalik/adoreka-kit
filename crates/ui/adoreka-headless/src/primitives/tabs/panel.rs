//! Tab panel content region for `primitives::tabs`.

use dioxus::prelude::*;

use super::context::{TabsContext, data_attrs};
use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Value matching the controlling [`super::Tab`].
    #[props(into)]
    pub value: String,
    /// Optional explicit positional index kept for API symmetry.
    #[props(default)]
    pub index: Option<usize>,
    /// Keeps the panel mounted in the DOM when inactive.
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Additional HTML attributes forwarded to the `role="tabpanel"` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Panel content.
    pub children: Element,
}

/// Accessible `role="tabpanel"` paired with a [`super::Tab`] of the same value.
#[component]
pub fn Panel(props: PanelProps) -> Element {
    let ctx = use_context::<TabsContext>();
    let is_active = (ctx.value)() == props.value;
    if !is_active && !(props.keep_mounted)() {
        return rsx! {};
    }

    let mut own = vec![
        Attribute::new("id", ctx.panel_id(&props.value), None, false),
        Attribute::new("role", "tabpanel", None, false),
        Attribute::new("aria-labelledby", ctx.tab_id(&props.value), None, false),
        Attribute::new("tabindex", if is_active { "0" } else { "-1" }, None, false),
        Attribute::new("data-slot", "tabs-panel", None, false),
        Attribute::new("data-state", if is_active { "active" } else { "inactive" }, None, false),
        Attribute::new(data_attrs::ORIENTATION, ctx.resolved_orientation().as_str(), None, false),
    ];
    push_flag_attr(&mut own, data_attrs::ACTIVE, is_active);
    push_flag_attr(&mut own, data_attrs::HIDDEN, !is_active);
    if !is_active {
        own.push(Attribute::new("hidden", "", None, false));
    }
    let merged = merge_attributes(vec![own, props.attributes]);

    rsx! {
        div { ..merged, {props.children} }
    }
}
