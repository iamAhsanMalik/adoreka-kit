//! Accessible carousel primitives (`aria-roledescription="carousel"`, slide navigation).

mod controls;

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::{
    RovingState, data_flag, merge_attributes, use_controlled, use_roving_state, use_unique_id,
};

pub use controls::{
    Indicator, IndicatorProps, Indicators, IndicatorsProps, Next, NextProps, Previous,
    PreviousProps,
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
pub(super) struct CarouselCtx {
    pub(super) base_id: Signal<String>,
    pub(super) active: Memo<usize>,
    pub(super) set_active: Callback<usize>,
    pub(super) slide_indices: Signal<BTreeSet<usize>>,
    pub(super) loop_slides: Signal<bool>,
    pub(super) orientation: Signal<CarouselOrientation>,
    pub(super) roving: RovingState,
    pub(super) slide_mounted: CopyValue<HashMap<usize, Rc<MountedData>>>,
}

impl CarouselCtx {
    pub(super) fn slide_id(self, index: usize) -> String {
        format!("{}-slide-{index}", self.base_id.read())
    }

    pub(super) fn slide_count(self) -> usize {
        self.slide_indices.read().len()
    }

    pub(super) fn register_slide(mut self, index: usize) {
        if !self.slide_indices.peek().contains(&index) {
            self.slide_indices.write().insert(index);
        }
    }

    pub(super) fn unregister_slide(mut self, index: usize) {
        if let Ok(mut set) = self.slide_indices.try_write() {
            set.remove(&index);
        }
        if let Ok(mut map) = self.slide_mounted.try_write() {
            map.remove(&index);
        }
    }

    pub(super) fn register_slide_mounted(mut self, index: usize, data: Rc<MountedData>) {
        if let Ok(mut map) = self.slide_mounted.try_write() {
            map.insert(index, data);
        }
    }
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
    let base_id = use_unique_id();
    let (active, set_active) =
        use_controlled(props.active_index, props.default_index, props.on_index_change);
    let slide_indices = use_signal(BTreeSet::new);
    let loop_val = props.loop_slides;
    let orient_val = props.orientation;
    let mut loop_slides = use_signal(|| loop_val);
    let mut orientation = use_signal(|| orient_val);
    use_effect(use_reactive!(|(loop_val,)| {
        if *loop_slides.peek() != loop_val {
            loop_slides.set(loop_val);
        }
    }));
    use_effect(use_reactive!(|(orient_val,)| {
        if *orientation.peek() != orient_val {
            orientation.set(orient_val);
        }
    }));
    let roving = use_roving_state(props.default_index);
    let slide_mounted = use_hook(|| CopyValue::new(HashMap::new()));
    use_context_provider(|| CarouselCtx {
        base_id,
        active,
        set_active,
        slide_indices,
        loop_slides,
        orientation,
        roving,
        slide_mounted,
    });
    rsx! {
        section {
            role: "region",
            aria_roledescription: "carousel",
            aria_label: "{props.aria_label}",
            "data-slot": "carousel",
            "data-orientation": orientation.read().as_str(),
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
    let merged = merge_attributes(vec![
        vec![Attribute::new("style", "overflow: hidden;", None, false)],
        props.attributes,
    ]);
    rsx! {
        div {
            "data-slot": "carousel-viewport",
            ..merged,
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
            "data-orientation": ctx.orientation.read().as_str(),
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
    let ctx = use_context::<CarouselCtx>();
    let idx = props.index;
    let mut last_idx = use_hook(|| CopyValue::new(None::<usize>));
    use_effect(use_reactive!(|(idx,)| {
        if let Some(prev) = last_idx.peek().filter(|&p| p != idx) {
            ctx.unregister_slide(prev);
        }
        last_idx.set(Some(idx));
        ctx.register_slide(idx);
    }));
    use_drop(move || {
        if let Some(prev) = last_idx.try_write().ok().and_then(|mut g| g.take()) {
            ctx.unregister_slide(prev);
        }
    });
    let is_active = (ctx.active)() == idx;
    let slide_num = idx.saturating_add(1);
    let total = ctx.slide_count().max(slide_num);
    let label = format!("{slide_num} of {total}");
    let slide_id = ctx.slide_id(idx);
    rsx! {
        div {
            id: "{slide_id}",
            role: "group",
            aria_roledescription: "slide",
            aria_label: "{label}",
            hidden: !is_active,
            "data-slot": "carousel-slide",
            "data-active": data_flag(is_active),
            onmounted: move |evt| ctx.register_slide_mounted(idx, evt.data()),
            ..props.attributes,
            {props.children}
        }
    }
}
