//! `Tabs::List` (`role="tablist"`) coordinating activation and focus looping.

use dioxus::prelude::*;

use crate::core::merge_attributes;

use super::context::TabsContext;
use super::data_attrs;

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Automatically activates a tab on keyboard focus (Base UI default: `false`).
    #[props(default)]
    pub activate_on_focus: ReadSignal<bool>,
    /// Loops roving focus at ends (Base UI default: `true`).
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub loop_focus: ReadSignal<bool>,
    /// Additional HTML attributes merged onto the tablist `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Tab`] items and optional [`super::Indicator`].
    pub children: Element,
}

/// Renders `role="tablist"`.
#[component]
pub fn List(props: ListProps) -> Element {
    let mut ctx = use_context::<TabsContext>();
    use_effect(move || {
        ctx.activate_on_focus.set((props.activate_on_focus)());
        ctx.loop_focus.set((props.loop_focus)());
    });

    let orient = (ctx.orientation)().as_str();
    let base = vec![
        Attribute::new("data-slot", "tabs-list", None, false),
        Attribute::new(data_attrs::ORIENTATION, orient, None, false),
        Attribute::new(
            data_attrs::ACTIVATION_DIRECTION,
            ctx.activation_direction.read().as_str(),
            None,
            false,
        ),
    ];
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div {
            role: "tablist",
            aria_orientation: orient,
            onmounted: move |evt| {
                let mut origin = ctx.list_origin;
                spawn(async move {
                    if let Ok(rect) = evt.data().get_client_rect().await {
                        origin.set(Some((
                            rect.origin.x,
                            rect.origin.y,
                            rect.size.width,
                            rect.size.height,
                        )));
                    }
                });
            },
            ..merged,
            {props.children}
        }
    }
}
