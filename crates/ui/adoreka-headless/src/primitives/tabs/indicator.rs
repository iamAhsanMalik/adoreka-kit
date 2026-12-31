//! `Tabs::Indicator` exposing `--active-tab-*` CSS custom properties.

use dioxus::prelude::*;

use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;

use super::context::{ActiveTabMetrics, TabsContext};
use super::{css_vars, data_attrs};

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Additional HTML attributes merged onto the indicator `<span>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom indicator content.
    #[props(default)]
    pub children: Element,
}

/// Formats `--active-tab-*` CSS custom properties from measured geometry.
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

/// Visual indicator tracking the active [`super::Tab`].
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<TabsContext>();
    let metrics = *ctx.active_tab_metrics.read();
    let mut base = vec![
        Attribute::new("data-slot", "tabs-indicator", None, false),
        Attribute::new(data_attrs::ORIENTATION, (ctx.orientation)().as_str(), None, false),
        Attribute::new(
            data_attrs::ACTIVATION_DIRECTION,
            ctx.activation_direction.read().as_str(),
            None,
            false,
        ),
    ];
    if metrics.is_some() {
        base.push(Attribute::new("style", format_indicator_style(metrics), None, false));
    } else {
        push_flag_attr(&mut base, data_attrs::HIDDEN, true);
    }
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        span {
            role: "presentation",
            aria_hidden: "true",
            ..merged,
            {props.children}
        }
    }
}
