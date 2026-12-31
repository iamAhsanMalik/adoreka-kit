//! `Tabs::List` (`role="tablist"`) container coordinating focus and activation options.

use dioxus::prelude::*;

use super::context::use_tabs_context;
use super::data_attrs;
use crate::core::merge_attributes;

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Whether focusing a tab via keyboard automatically activates it (default: `false`).
    #[props(default)]
    pub activate_on_focus: ReadSignal<bool>,
    /// Whether keyboard navigation wraps around the ends (default: `true`).
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub loop_focus: ReadSignal<bool>,
    /// Additional global attributes merged onto the tablist element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child elements (`Tab`s and optional `Indicator`).
    pub children: Element,
}

/// Renders the `role="tablist"` wrapper for [`super::Tab`] items.
#[component]
pub fn List(props: ListProps) -> Element {
    let mut ctx = use_tabs_context();

    use_effect(move || {
        ctx.activate_on_focus.set((props.activate_on_focus)());
        ctx.loop_focus.set((props.loop_focus)());
    });

    let orientation_attr = (ctx.orientation)().as_str();
    let direction_attr = ctx.activation_direction.read().as_str();

    let merged = merge_attributes(vec![
        vec![
            Attribute::new("role", "tablist", None, false),
            Attribute::new("aria-orientation", orientation_attr, None, false),
            Attribute::new(data_attrs::ORIENTATION, orientation_attr, None, false),
            Attribute::new(data_attrs::ACTIVATION_DIRECTION, direction_attr, None, false),
        ],
        props.attributes,
    ]);

    rsx! {
        div {
            ..merged,
            onmounted: move |event: MountedEvent| {
                let mut list_origin = ctx.list_origin;
                spawn(async move {
                    if let Ok(rect) = event.data().get_client_rect().await {
                        list_origin.set(Some((
                            rect.origin.x,
                            rect.origin.y,
                            rect.size.width,
                            rect.size.height,
                        )));
                    }
                });
            },
            {props.children}
        }
    }
}
