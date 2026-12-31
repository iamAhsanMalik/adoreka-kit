//! Collapsible content panel with `keep_mounted` and `hidden_until_found` support.

use dioxus::prelude::*;

use super::context::{CollapsibleContext, PanelHiddenMode, format_panel_size_vars};
use super::data_attrs;
use crate::core::attributes::use_sync_explicit_id;
use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Keeps the panel in the DOM while closed using the boolean `hidden` attribute.
    ///
    /// Ignored when `hidden_until_found` is `true`. Defaults to `false`.
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Uses `hidden="until-found"` when closed so browser find-in-page can reveal content.
    ///
    /// Overrides `keep_mounted`. Defaults to `false`.
    #[props(default)]
    pub hidden_until_found: ReadSignal<bool>,
    /// Optional Blitz-safe panel height override (in pixels) for `--collapsible-panel-height`.
    #[props(default)]
    pub measured_height_px: ReadSignal<Option<f64>>,
    /// Optional Blitz-safe panel width override (in pixels) for `--collapsible-panel-width`.
    #[props(default)]
    pub measured_width_px: ReadSignal<Option<f64>>,
    /// Additional HTML/ARIA/data attributes merged onto the panel `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Panel contents.
    pub children: Element,
}

/// Collapsible region controlled by [`super::Trigger`].
#[component]
pub fn Panel(props: PanelProps) -> Element {
    let mut ctx = use_context::<CollapsibleContext>();
    use_sync_explicit_id(ctx.panel_id, &props.attributes);

    let is_open = (ctx.open)();
    let is_present = ctx.animated.render();
    let is_disabled = (ctx.disabled)();
    let is_ending = !is_open && is_present;
    let hidden_mode = PanelHiddenMode::resolve(
        is_open,
        is_present,
        (props.keep_mounted)(),
        (props.hidden_until_found)(),
    );

    let mounted_now = hidden_mode.is_mounted();
    use_effect(move || {
        if (ctx.panel_mounted)() != mounted_now {
            ctx.panel_mounted.set(mounted_now);
        }
    });

    if !mounted_now {
        return rsx! {};
    }

    let panel_id = (ctx.panel_id)();
    let size_vars_style =
        format_panel_size_vars((props.measured_width_px)(), (props.measured_height_px)());

    let mut base_attrs = Vec::with_capacity(5);
    push_flag_attr(&mut base_attrs, data_attrs::OPEN, is_open);
    push_flag_attr(&mut base_attrs, data_attrs::CLOSED, !is_open);
    push_flag_attr(&mut base_attrs, data_attrs::DISABLED, is_disabled);
    push_flag_attr(&mut base_attrs, data_attrs::ENDING_STYLE, is_ending);
    if let Some(style) = size_vars_style {
        base_attrs.push(Attribute::new("style", style, None, false));
    }
    let merged = merge_attributes(vec![base_attrs, props.attributes]);

    rsx! {
        div {
            id: panel_id,
            hidden: hidden_mode.hidden_attr(),
            onmounted: move |evt| ctx.animated.onmounted(evt.data()),
            ..merged,
            {props.children}
        }
    }
}
