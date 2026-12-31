//! Active tab visual indicator component for `primitives::tabs`.

use dioxus::prelude::*;

use super::context::{TabsContext, css_vars, data_attrs};
use crate::core::merge_attributes;

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Optional active tab left offset in pixels.
    #[props(default)]
    pub left_px: ReadSignal<Option<f64>>,
    /// Optional active tab right offset in pixels.
    #[props(default)]
    pub right_px: ReadSignal<Option<f64>>,
    /// Optional active tab top offset in pixels.
    #[props(default)]
    pub top_px: ReadSignal<Option<f64>>,
    /// Optional active tab bottom offset in pixels.
    #[props(default)]
    pub bottom_px: ReadSignal<Option<f64>>,
    /// Optional active tab width in pixels.
    #[props(default)]
    pub width_px: ReadSignal<Option<f64>>,
    /// Optional active tab height in pixels.
    #[props(default)]
    pub height_px: ReadSignal<Option<f64>>,
    /// Additional HTML attributes forwarded to the indicator element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

fn format_px(val: Option<f64>) -> String {
    val.map_or_else(|| "0px".to_owned(), |px| format!("{px}px"))
}

/// Decorative indicator exposing active tab geometry via CSS custom properties.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<TabsContext>();
    let style = format!(
        "{}: {}; {}: {}; {}: {}; {}: {}; {}: {}; {}: {};",
        css_vars::ACTIVE_TAB_LEFT,
        format_px((props.left_px)()),
        css_vars::ACTIVE_TAB_RIGHT,
        format_px((props.right_px)()),
        css_vars::ACTIVE_TAB_TOP,
        format_px((props.top_px)()),
        css_vars::ACTIVE_TAB_BOTTOM,
        format_px((props.bottom_px)()),
        css_vars::ACTIVE_TAB_WIDTH,
        format_px((props.width_px)()),
        css_vars::ACTIVE_TAB_HEIGHT,
        format_px((props.height_px)()),
    );
    let own = vec![
        Attribute::new("aria-hidden", "true", None, false),
        Attribute::new("data-slot", "tabs-indicator", None, false),
        Attribute::new(data_attrs::ORIENTATION, ctx.resolved_orientation().as_str(), None, false),
        Attribute::new(
            data_attrs::ACTIVATION_DIRECTION,
            (ctx.activation_direction)().as_str(),
            None,
            false,
        ),
        Attribute::new("style", style, None, false),
    ];
    let merged = merge_attributes(vec![own, props.attributes]);

    rsx! {
        span { ..merged }
    }
}
