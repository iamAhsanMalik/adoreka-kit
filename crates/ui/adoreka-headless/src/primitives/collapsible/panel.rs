//! Collapsible panel component for `primitives::collapsible`.

use dioxus::prelude::*;

use super::context::{CollapsibleContext, data_attrs, panel_css_vars};
use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Optional explicit DOM `id` for the panel.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,
    /// Keeps the panel mounted in the DOM when collapsed.
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Uses `hidden="until-found"` when collapsed and kept mounted.
    #[props(default)]
    pub hidden_until_found: ReadSignal<bool>,
    /// Optional measured height in pixels for `--collapsible-panel-height`.
    #[props(default)]
    pub measured_height_px: ReadSignal<Option<f64>>,
    /// Optional measured width in pixels for `--collapsible-panel-width`.
    #[props(default)]
    pub measured_width_px: ReadSignal<Option<f64>>,
    /// Additional HTML attributes forwarded to the panel element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Panel content.
    pub children: Element,
}

fn build_panel_attrs(
    panel_id: String,
    is_open: bool,
    is_disabled: bool,
    hidden_until_found: bool,
    style_vars: String,
    extra: Vec<Attribute>,
) -> Vec<Attribute> {
    let mut own = vec![
        Attribute::new("id", panel_id, None, false),
        Attribute::new("data-slot", "collapsible-content", None, false),
        Attribute::new("data-state", if is_open { "open" } else { "closed" }, None, false),
        Attribute::new("style", style_vars, None, false),
    ];
    push_flag_attr(&mut own, data_attrs::OPEN, is_open);
    push_flag_attr(&mut own, data_attrs::CLOSED, !is_open);
    push_flag_attr(&mut own, data_attrs::DISABLED, is_disabled);
    if !is_open {
        let hidden_val = if hidden_until_found { "until-found" } else { "" };
        own.push(Attribute::new("hidden", hidden_val, None, false));
    }
    merge_attributes(vec![own, extra])
}

/// Content region revealed and hidden by [`super::Trigger`].
#[component]
pub fn Panel(props: PanelProps) -> Element {
    let mut ctx = use_context::<CollapsibleContext>();
    use_effect(move || {
        if let Some(explicit) = (props.id)()
            && (ctx.panel_id)() != explicit
        {
            ctx.panel_id.set(explicit);
        }
    });

    let is_open = (ctx.open)();
    let keep_mounted = (ctx.keep_mounted)() || (props.keep_mounted)();
    if !is_open && !keep_mounted {
        return rsx! {};
    }

    let style_vars =
        panel_css_vars(is_open, (props.measured_height_px)(), (props.measured_width_px)());
    let merged = build_panel_attrs(
        (ctx.panel_id)(),
        is_open,
        (ctx.disabled)(),
        (props.hidden_until_found)(),
        style_vars,
        props.attributes,
    );

    rsx! {
        div { ..merged, {props.children} }
    }
}
