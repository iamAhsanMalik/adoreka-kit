//! Accessible avatar primitives with cached image detection and fallback handling.

use dioxus::prelude::*;

use crate::core::{ImageLoadStatus, dom, use_unique_id};

/// Loading lifecycle state of an [`Image`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarState {
    /// Image has not finished loading yet.
    #[default]
    Loading,
    /// Image loaded successfully.
    Loaded,
    /// Image failed to load; show [`Fallback`].
    Error,
    /// No image source provided; show [`Fallback`].
    Empty,
}

#[derive(Clone, Copy)]
struct AvatarCtx {
    state: Signal<AvatarState>,
    on_load: Option<Callback<()>>,
    on_error: Option<Callback<()>>,
    on_state_change: Option<Callback<AvatarState>>,
}

impl AvatarCtx {
    fn transition(mut self, next: AvatarState) {
        if *self.state.peek() == next {
            return;
        }
        self.state.set(next);
        if let Some(cb) = self.on_state_change {
            cb.call(next);
        }
        match next {
            AvatarState::Loaded => {
                if let Some(cb) = self.on_load {
                    cb.call(());
                }
            }
            AvatarState::Error => {
                if let Some(cb) = self.on_error {
                    cb.call(());
                }
            }
            AvatarState::Loading | AvatarState::Empty => {}
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Callback fired when the avatar image finishes loading.
    #[props(default)]
    pub on_load: Option<Callback<()>>,
    /// Callback fired when the avatar image fails to load.
    #[props(default)]
    pub on_error: Option<Callback<()>>,
    /// Callback fired whenever [`AvatarState`] transitions.
    #[props(default)]
    pub on_state_change: Option<Callback<AvatarState>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Image`] and [`Fallback`] elements.
    pub children: Element,
}

/// Top-level avatar container (`role="img"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let state = use_signal(AvatarState::default);
    use_context_provider(|| AvatarCtx {
        state,
        on_load: props.on_load,
        on_error: props.on_error,
        on_state_change: props.on_state_change,
    });

    let state_token = match *state.read() {
        AvatarState::Loading => "loading",
        AvatarState::Loaded => "loaded",
        AvatarState::Error => "error",
        AvatarState::Empty => "empty",
    };

    rsx! {
        span {
            role: "img",
            "data-slot": "avatar",
            "data-state": state_token,
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Image`].
#[derive(Props, Clone, PartialEq)]
pub struct ImageProps {
    /// Image URL or asset source.
    pub src: ReadSignal<String>,
    /// Required accessible alternative text (WCAG 1.1.1; pass `""` for decorative images).
    pub alt: ReadSignal<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Avatar image element updating parent [`Root`] state on load, cache hit, or error.
#[component]
pub fn Image(props: ImageProps) -> Element {
    let ctx = use_context::<AvatarCtx>();
    let img_id = use_unique_id();
    let src = props.src.cloned();
    let is_empty = src.trim().is_empty();
    let mut last_src = use_signal(|| src.clone());

    use_effect(use_reactive!(|(src,)| {
        if src.trim().is_empty() {
            ctx.transition(AvatarState::Empty);
            return;
        }
        if *last_src.peek() != src {
            last_src.set(src.clone());
            ctx.transition(AvatarState::Loading);
        }
        let status = dom::check_image_complete(&img_id.cloned(), &src);
        match status {
            ImageLoadStatus::Loaded | ImageLoadStatus::Unsupported => {
                ctx.transition(AvatarState::Loaded);
            }
            ImageLoadStatus::Error => ctx.transition(AvatarState::Error),
            ImageLoadStatus::Pending => {}
        }
    }));

    if is_empty {
        return rsx! {};
    }
    let loaded = *ctx.state.read() == AvatarState::Loaded;

    rsx! {
        img {
            id: "{img_id}",
            src: props.src,
            alt: props.alt,
            "data-slot": "avatar-image",
            hidden: !loaded,
            onload: move |_| ctx.transition(AvatarState::Loaded),
            onerror: move |_| ctx.transition(AvatarState::Error),
            ..props.attributes,
        }
    }
}

/// Props for [`Fallback`].
#[derive(Props, Clone, PartialEq)]
pub struct FallbackProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Fallback initials or icon markup.
    pub children: Element,
}

/// Displayed while the avatar image is loading or after a load error.
#[component]
pub fn Fallback(props: FallbackProps) -> Element {
    let ctx = use_context::<AvatarCtx>();
    if *ctx.state.read() == AvatarState::Loaded {
        return rsx! {};
    }
    rsx! {
        span {
            "data-slot": "avatar-fallback",
            ..props.attributes,
            {props.children}
        }
    }
}
