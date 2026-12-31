//! `Tabs::Indicator` element exposing `--active-tab-*` CSS variables.
//!
//! Blitz-safe: never calls `document::eval`. When geometry metrics are unavailable,
//! the indicator still renders with `data-hidden` so CSS fallbacks work cleanly.

use dioxus::prelude::*;

use super::context::{ActiveTabMetrics, use_tabs_context};
use super::{css_vars, data_attrs};
use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Additional global attributes merged onto the indicator element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional inner content for custom indicator visuals.
    #[props(default)]
    pub children: Element,
}

/// Formats `--active-tab-*` inline CSS variable declarations from measured geometry.
#[must_use]
pub fn format_indicator_style(metrics: Option<ActiveTabMetrics>) -> String {
    let Some(m) = metrics else {
        return String::new();
    };
    format!(
        "{}: {}px; {}: {}px; {}: {}px; {}: {}px; {}: {}px; {}: {}px;",
        css_vars::ACTIVE_TAB_LEFT,
        m.left,
        css_vars::ACTIVE_TAB_RIGHT,
        m.right,
        css_vars::ACTIVE_TAB_TOP,
        m.top,
        css_vars::ACTIVE_TAB_BOTTOM,
        m.bottom,
        css_vars::ACTIVE_TAB_WIDTH,
        m.width,
        css_vars::ACTIVE_TAB_HEIGHT,
        m.height,
    )
}

/// Renders the active tab indicator inside [`super::List`].
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_tabs_context();
    let metrics = *ctx.active_tab_metrics.read();
    let orientation_attr = (ctx.orientation)().as_str();
    let direction_attr = ctx.activation_direction.read().as_str();
    let style_value = format_indicator_style(metrics);

    let mut attrs = vec![
        Attribute::new("role", "presentation", None, false),
        Attribute::new("aria-hidden", "true", None, false),
        Attribute::new(data_attrs::ORIENTATION, orientation_attr, None, false),
        Attribute::new(data_attrs::ACTIVATION_DIRECTION, direction_attr, None, false),
    ];

    if metrics.is_some() {
        attrs.push(Attribute::new("style", style_value, None, false));
    } else {
        push_flag_attr(&mut attrs, data_attrs::HIDDEN, true);
    }

    let merged = merge_attributes(vec![attrs, props.attributes]);

    rsx! {
        span { ..merged, {props.children} }
    }
}
