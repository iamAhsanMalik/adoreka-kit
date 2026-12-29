//! Carousel navigation controls and slide indicator tabs.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::{CarouselCtx, CarouselOrientation};
use crate::core::{aria_bool, data_flag, roving_next_index};

/// Props for [`Previous`].
#[derive(Props, Clone, PartialEq)]
pub struct PreviousProps {
    /// Accessible label.
    #[props(default = "Previous slide".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Button navigating to the previous slide.
#[component]
pub fn Previous(props: PreviousProps) -> Element {
    let ctx = use_context::<CarouselCtx>();
    let count = ctx.slide_count();
    let is_disabled = count == 0 || (!*ctx.loop_slides.read() && (ctx.active)() == 0);
    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            aria_label: "{props.aria_label}",
            "data-slot": "carousel-prev",
            onclick: move |_| {
                let total = ctx.slide_count_peek();
                let cur = (ctx.active)();
                let loop_s = *ctx.loop_slides.peek();
                if total == 0 || (!loop_s && cur == 0) {
                    return;
                }
                let next = roving_next_index(cur, total, -1, loop_s);
                ctx.set_active.call(next);
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Next`].
#[derive(Props, Clone, PartialEq)]
pub struct NextProps {
    /// Accessible label.
    #[props(default = "Next slide".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Button navigating to the next slide.
#[component]
pub fn Next(props: NextProps) -> Element {
    let ctx = use_context::<CarouselCtx>();
    let count = ctx.slide_count();
    let is_disabled =
        count == 0 || (!*ctx.loop_slides.read() && (ctx.active)() >= count.saturating_sub(1));
    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            aria_label: "{props.aria_label}",
            "data-slot": "carousel-next",
            onclick: move |_| {
                let total = ctx.slide_count_peek();
                let cur = (ctx.active)();
                let loop_s = *ctx.loop_slides.peek();
                if total == 0 || (!loop_s && cur >= total.saturating_sub(1)) {
                    return;
                }
                let next = roving_next_index(cur, total, 1, loop_s);
                ctx.set_active.call(next);
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Indicators`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorsProps {
    /// Accessible label for the indicator tablist.
    #[props(default = "Slide indicators".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Indicator`] buttons.
    pub children: Element,
}

/// Grouping wrapper for slide indicator tabs (`role="tablist"`).
#[component]
pub fn Indicators(props: IndicatorsProps) -> Element {
    let ctx = use_context::<CarouselCtx>();
    rsx! {
        div {
            role: "tablist",
            aria_label: "{props.aria_label}",
            aria_orientation: ctx.orientation.read().as_str(),
            "data-slot": "carousel-indicators",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Target slide index.
    pub index: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Slide jump indicator button (`role="tab"`, `aria-selected`, `aria-controls`).
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<CarouselCtx>();
    let idx = props.index;
    let is_active = (ctx.active)() == idx;
    let item_id = ctx.roving.item_id(idx);
    let slide_id = ctx.slide_id(idx);
    ctx.roving.register(idx, item_id.clone(), false);
    let tab_index = if ctx.roving.is_tab_stop(idx) { 0 } else { -1 };
    let label = format!("Go to slide {}", idx.saturating_add(1));
    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "tab",
            tabindex: "{tab_index}",
            aria_label: "{label}",
            aria_selected: aria_bool(is_active),
            aria_controls: "{slide_id}",
            "data-slot": "carousel-indicator",
            "data-active": data_flag(is_active),
            onmounted: move |evt| ctx.roving.register_mounted(idx, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(idx),
            onclick: move |_| {
                ctx.roving.set_focused(idx);
                ctx.set_active.call(idx);
            },
            onkeydown: move |evt: KeyboardEvent| {
                let horiz = *ctx.orientation.peek() == CarouselOrientation::Horizontal;
                let loop_slides = *ctx.loop_slides.peek();
                let target = match (horiz, evt.key()) {
                    (true, Key::Named(NamedKey::ArrowRight))
                    | (false, Key::Named(NamedKey::ArrowDown)) => {
                        ctx.roving.focus_move(idx, 1, loop_slides)
                    }
                    (true, Key::Named(NamedKey::ArrowLeft))
                    | (false, Key::Named(NamedKey::ArrowUp)) => {
                        ctx.roving.focus_move(idx, -1, loop_slides)
                    }
                    (_, Key::Named(NamedKey::Home)) => ctx.roving.focus_first(),
                    (_, Key::Named(NamedKey::End)) => ctx.roving.focus_last(),
                    _ => return,
                };
                evt.prevent_default();
                ctx.set_active.call(target);
            },
            ..props.attributes,
        }
    }
}
