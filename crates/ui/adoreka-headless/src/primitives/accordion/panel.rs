//! `Accordion::Panel` collapsible region with `keep_mounted` and `hidden_until_found`.

use dioxus::prelude::*;

use super::context::{
    AccordionContext, AccordionItemContext, panel_css_vars, resolve_panel_visibility,
};
use super::data_attrs;
use crate::core::attributes::use_sync_explicit_id;
use crate::core::events::push_flag_attr;
use crate::core::render::TransitionStatus;
use crate::core::{aria_bool, data_flag, merge_attributes, use_animated_open};

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Overrides `Root.keep_mounted` when `Some`.
    #[props(default)]
    pub keep_mounted: ReadSignal<Option<bool>>,
    /// Overrides `Root.hidden_until_found` when `Some`.
    #[props(default)]
    pub hidden_until_found: ReadSignal<Option<bool>>,
    /// Additional HTML attributes merged onto the panel `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Panel content.
    pub children: Element,
}

/// Region (`role="region"`) controlled by [`super::Trigger`].
#[component]
pub fn Panel(props: PanelProps) -> Element {
    let root = use_context::<AccordionContext>();
    let item = use_context::<AccordionItemContext>();
    use_sync_explicit_id(item.panel_id, &props.attributes);

    let open_memo = use_memo(move || item.is_open(&root));
    let anim = use_animated_open(open_memo);
    let is_open = open_memo();
    let keep_mounted = (props.keep_mounted)().unwrap_or_else(|| (root.keep_mounted)());
    let hidden_until_found =
        (props.hidden_until_found)().unwrap_or_else(|| (root.hidden_until_found)());

    let vis = resolve_panel_visibility(is_open, anim.render(), keep_mounted, hidden_until_found);
    if !vis.should_render {
        return rsx! {};
    }

    let status = match (is_open, anim.render()) {
        (true, _) => TransitionStatus::Idle,
        (false, true) => TransitionStatus::Ending,
        (false, false) => TransitionStatus::Undefined,
    };
    let (starting, ending) = status.style_flags();
    let tid = item.trigger_id.read().clone();
    let cid = item.panel_id.read().clone();

    let mut base = vec![
        Attribute::new("id", cid, None, false),
        Attribute::new("data-slot", "accordion-content", None, false),
        Attribute::new("data-state", if is_open { "open" } else { "closed" }, None, false),
        Attribute::new(data_attrs::OPEN, aria_bool(is_open), None, false),
        Attribute::new(
            data_attrs::ORIENTATION,
            root.effective_orientation().as_str(),
            None,
            false,
        ),
        Attribute::new(data_attrs::INDEX, item.index.to_string(), None, false),
        Attribute::new("style", panel_css_vars(is_open), None, false),
    ];
    if let Some(closed) = data_flag(!is_open) {
        base.push(Attribute::new("data-closed", closed, None, false));
    }
    push_flag_attr(&mut base, data_attrs::DISABLED, item.is_disabled(&root));
    push_flag_attr(&mut base, data_attrs::STARTING_STYLE, starting);
    push_flag_attr(&mut base, data_attrs::ENDING_STYLE, ending);
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div {
            role: "region",
            aria_labelledby: "{tid}",
            hidden: vis.hidden_attr,
            onmounted: move |evt| anim.onmounted(evt.data()),
            ..merged,
            {props.children}
        }
    }
}
