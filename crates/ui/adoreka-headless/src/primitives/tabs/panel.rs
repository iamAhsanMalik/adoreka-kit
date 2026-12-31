//! `Tabs::Panel` (`role="tabpanel"`) with `keep_mounted` support.

use dioxus::prelude::*;

use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;

use super::context::TabsContext;
use super::data_attrs;

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Value matching its controlling [`super::Tab`].
    pub value: String,
    /// Keeps the panel mounted while inactive (default `false`).
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Additional HTML attributes merged onto the panel `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Panel contents.
    pub children: Element,
}

/// Renders `role="tabpanel"` associated with its [`super::Tab`].
#[component]
pub fn Panel(props: PanelProps) -> Element {
    let ctx = use_context::<TabsContext>();
    let is_active = ctx.is_active(&props.value);
    if !is_active && !(props.keep_mounted)() {
        return rsx! {};
    }

    let pid = ctx.panel_id(&props.value);
    let tid = ctx.tab_id(&props.value);
    let mut base = vec![
        Attribute::new("id", pid, None, false),
        Attribute::new("data-slot", "tabs-panel", None, false),
        Attribute::new(data_attrs::ORIENTATION, (ctx.orientation)().as_str(), None, false),
    ];
    push_flag_attr(&mut base, data_attrs::HIDDEN, !is_active);
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div {
            role: "tabpanel",
            aria_labelledby: "{tid}",
            tabindex: if is_active { "0" } else { "-1" },
            hidden: (!is_active).then_some(""),
            ..merged,
            {props.children}
        }
    }
}
