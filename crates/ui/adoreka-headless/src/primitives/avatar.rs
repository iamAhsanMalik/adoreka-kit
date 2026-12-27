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
}

#[derive(Clone, Copy)]
struct AvatarCtx {
    state: Signal<AvatarState>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Image`] and [`Fallback`] elements.
    pub children: Element,
}

/// Top-level avatar container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let state = use_signal(AvatarState::default);
    use_context_provider(|| AvatarCtx { state });

    let state_token = match *state.read() {
        AvatarState::Loading => "loading",
        AvatarState::Loaded => "loaded",
        AvatarState::Error => "error",
    };

    rsx! {
        span {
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
    let mut ctx = use_context::<AvatarCtx>();
    let img_id = use_unique_id();
    let src = props.src.cloned();
    let mut last_src = use_signal(|| src.clone());

    use_effect(use_reactive!(|(src,)| {
        if *last_src.peek() != src {
            last_src.set(src.clone());
            ctx.state.set(AvatarState::Loading);
        }
        let status = dom::check_image_complete(&img_id.cloned(), &src);
        match status {
            ImageLoadStatus::Loaded | ImageLoadStatus::Unsupported => {
                ctx.state.set(AvatarState::Loaded);
            }
            ImageLoadStatus::Error => ctx.state.set(AvatarState::Error),
            ImageLoadStatus::Pending => {}
        }
    }));

    let loaded = *ctx.state.read() == AvatarState::Loaded;

    rsx! {
        img {
            id: "{img_id}",
            src: props.src,
            alt: props.alt,
            "data-slot": "avatar-image",
            hidden: !loaded,
            onload: move |_| ctx.state.set(AvatarState::Loaded),
            onerror: move |_| ctx.state.set(AvatarState::Error),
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
