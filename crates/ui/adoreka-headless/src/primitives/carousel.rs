//! Accessible carousel primitives (`aria-roledescription="carousel"`, slide navigation).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    RovingState, aria_bool, data_flag, roving_next_index, use_controlled, use_roving_state,
};

/// Carousel scroll/navigation axis emitted as `data-orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CarouselOrientation {
    /// Left/right slide progression.
    #[default]
    Horizontal,
    /// Top/bottom slide progression.
    Vertical,
}

impl CarouselOrientation {
    /// Returns the `data-orientation` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

#[derive(Clone, Copy)]
struct CarouselCtx {
    active: Memo<usize>,
    set_active: Callback<usize>,
    slide_count: Signal<usize>,
    loop_slides: bool,
    orientation: CarouselOrientation,
    roving: RovingState,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled active slide index.
    pub active_index: ReadSignal<Option<usize>>,
    /// Default active slide index.
    #[props(default = 0)]
    pub default_index: usize,
    /// Wraps from last slide back to first when `true`.
    #[props(default = true)]
    pub loop_slides: bool,
    /// Carousel axis.
    #[props(default)]
    pub orientation: CarouselOrientation,
    /// Accessible carousel region label.
    #[props(default = "Carousel".to_string())]
    pub aria_label: String,
    /// Callback fired when active slide changes.
    #[props(default)]
    pub on_index_change: Callback<usize>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child viewport, controls, and indicators.
    pub children: Element,
}

/// Top-level carousel landmark (`role="region"`, `aria-roledescription="carousel"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let (active, set_active) =
        use_controlled(props.active_index, props.default_index, props.on_index_change);
    let slide_count = use_signal(|| 0usize);
    let roving = use_roving_state(props.default_index);
    use_context_provider(|| CarouselCtx {
        active,
        set_active,
        slide_count,
        loop_slides: props.loop_slides,
        orientation: props.orientation,
        roving,
    });
    rsx! {
        section {
            role: "region",
            aria_roledescription: "carousel",
            aria_label: "{props.aria_label}",
            "data-slot": "carousel",
            "data-orientation": props.orientation.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Viewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ViewportProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Track`] element.
    pub children: Element,
}

/// Clipping viewport around [`Track`].
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    rsx! {
        div {
            "data-slot": "carousel-viewport",
            style: "overflow: hidden;",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Track`].
#[derive(Props, Clone, PartialEq)]
pub struct TrackProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Slide`] elements.
    pub children: Element,
}

/// Flex track containing carousel [`Slide`] elements.
#[component]
pub fn Track(props: TrackProps) -> Element {
    let ctx = use_context::<CarouselCtx>();
    rsx! {
        div {
            "data-slot": "carousel-track",
            "data-orientation": ctx.orientation.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Slide`].
#[derive(Props, Clone, PartialEq)]
pub struct SlideProps {
    /// Zero-based slide index.
    pub index: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Slide content.
    pub children: Element,
}

/// Individual slide (`role="group"`, `aria-roledescription="slide"`).
#[component]
pub fn Slide(props: SlideProps) -> Element {
    let mut ctx = use_context::<CarouselCtx>();
    use_hook(move || {
        let next = (*ctx.slide_count.peek()).max(props.index + 1);
        ctx.slide_count.set(next);
    });
    let is_active = (ctx.active)() == props.index;
    let total = *ctx.slide_count.read();
    let label = format!("{} of {total}", props.index + 1);
    rsx! {
        div {
            role: "group",
            aria_roledescription: "slide",
            aria_label: "{label}",
            hidden: !is_active,
            "data-slot": "carousel-slide",
            "data-active": data_flag(is_active),
            ..props.attributes,
            {props.children}
        }
    }
}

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
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-slot": "carousel-prev",
            onclick: move |_| {
                let next = roving_next_index((ctx.active)(), *ctx.slide_count.read(), -1, ctx.loop_slides);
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
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-slot": "carousel-next",
            onclick: move |_| {
                let next = roving_next_index((ctx.active)(), *ctx.slide_count.read(), 1, ctx.loop_slides);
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
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Indicator`] buttons.
    pub children: Element,
}

/// Grouping wrapper for slide indicator dots.
#[component]
pub fn Indicators(props: IndicatorsProps) -> Element {
    rsx! { div { role: "tablist", "data-slot": "carousel-indicators", ..props.attributes, {props.children} } }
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

/// Slide jump indicator button (`role="tab"`, `aria-selected`).
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<CarouselCtx>();
    let is_active = (ctx.active)() == props.index;
    let item_id = ctx.roving.item_id(props.index);
    ctx.roving.register(props.index, item_id.clone(), false);
    let tab_index = if ctx.roving.is_tab_stop(props.index) { 0 } else { -1 };
    let label = format!("Go to slide {}", props.index + 1);
    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "tab",
            tabindex: "{tab_index}",
            aria_label: "{label}",
            aria_selected: aria_bool(is_active),
            "data-slot": "carousel-indicator",
            "data-active": data_flag(is_active),
            onfocus: move |_| ctx.roving.set_focused(props.index),
            onclick: move |_| {
                ctx.roving.set_focused(props.index);
                ctx.set_active.call(props.index);
            },
            onkeydown: move |evt: KeyboardEvent| {
                let horiz = ctx.orientation == CarouselOrientation::Horizontal;
                let target = match (horiz, evt.key()) {
                    (true, Key::Named(NamedKey::ArrowRight))
                    | (false, Key::Named(NamedKey::ArrowDown)) => {
                        ctx.roving.focus_move(props.index, 1, ctx.loop_slides)
                    }
                    (true, Key::Named(NamedKey::ArrowLeft))
                    | (false, Key::Named(NamedKey::ArrowUp)) => {
                        ctx.roving.focus_move(props.index, -1, ctx.loop_slides)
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
