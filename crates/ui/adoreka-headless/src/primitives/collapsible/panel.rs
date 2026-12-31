//! `Collapsible::Panel` with `keep_mounted`, `hidden_until_found`, and size CSS vars.

use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::events::push_flag_attr;
use crate::core::render::TransitionStatus;
use crate::core::{merge_attributes, use_animated_open};

use super::context::{CollapsibleContext, PanelHiddenMode, format_panel_size_vars};
use super::data_attrs;

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Keeps the panel mounted while closed (ignored if `hidden_until_found` is `true`).
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Uses `hidden="until-found"` when closed for browser find-in-page and SEO.
    #[props(default)]
    pub hidden_until_found: ReadSignal<bool>,
    /// Optional Blitz-safe height override in pixels for `--collapsible-panel-height`.
    #[props(default)]
    pub measured_height_px: ReadSignal<Option<f64>>,
    /// Optional Blitz-safe width override in pixels for `--collapsible-panel-width`.
    #[props(default)]
    pub measured_width_px: ReadSignal<Option<f64>>,
    /// Additional HTML attributes merged onto the panel `<div>`.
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

    let anim = use_animated_open(ctx.open);
    let is_open = (ctx.open)();
    let mode = PanelHiddenMode::resolve(
        is_open,
        anim.render(),
        (props.keep_mounted)(),
        (props.hidden_until_found)(),
    );

    let mounted_now = mode.is_mounted();
    use_effect(use_reactive!(|(mounted_now,)| {
        if *ctx.panel_mounted.peek() != mounted_now {
            ctx.panel_mounted.set(mounted_now);
        }
    }));

    if !mounted_now {
        return rsx! {};
    }

    let status = match (is_open, anim.render()) {
        (true, _) => TransitionStatus::Idle,
        (false, true) => TransitionStatus::Ending,
        (false, false) => TransitionStatus::Undefined,
    };
    let (starting, ending) = status.style_flags();
    let cid = ctx.panel_id.read().clone();
    let style =
        format_panel_size_vars(is_open, (props.measured_width_px)(), (props.measured_height_px)());

    let mut base = vec![
        Attribute::new("id", cid, None, false),
        Attribute::new("data-slot", "collapsible-panel", None, false),
        Attribute::new("style", style, None, false),
    ];
    push_flag_attr(&mut base, data_attrs::OPEN, is_open);
    push_flag_attr(&mut base, data_attrs::CLOSED, !is_open);
    push_flag_attr(&mut base, data_attrs::DISABLED, (ctx.disabled)());
    push_flag_attr(&mut base, data_attrs::STARTING_STYLE, starting);
    push_flag_attr(&mut base, data_attrs::ENDING_STYLE, ending);
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div {
            hidden: mode.hidden_attr(),
            onmounted: move |evt| anim.onmounted(evt.data()),
            ..merged,
            {props.children}
        }
    }
}
