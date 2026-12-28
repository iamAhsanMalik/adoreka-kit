//! Accessible avatar primitives with cached image detection and fallback handling.

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{ImageLoadStatus, dom, merge_attributes, use_unique_id};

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
    on_load: Signal<Option<Callback<()>>>,
    on_error: Signal<Option<Callback<()>>>,
    on_state_change: Signal<Option<Callback<AvatarState>>>,
}

impl AvatarCtx {
    fn transition(mut self, next: AvatarState) {
        if *self.state.peek() == next {
            return;
        }
        self.state.set(next);
        if let Some(cb) = *self.on_state_change.peek() {
            cb.call(next);
        }
        match next {
            AvatarState::Loaded => {
                if let Some(cb) = *self.on_load.peek() {
                    cb.call(());
                }
            }
            AvatarState::Error => {
                if let Some(cb) = *self.on_error.peek() {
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
    let on_load_prop = props.on_load;
    let on_error_prop = props.on_error;
    let on_state_change_prop = props.on_state_change;
    let mut on_load = use_signal(|| on_load_prop);
    let mut on_error = use_signal(|| on_error_prop);
    let mut on_state_change = use_signal(|| on_state_change_prop);
    use_effect(use_reactive!(|(on_load_prop, on_error_prop, on_state_change_prop)| {
        if *on_load.peek() != on_load_prop {
            on_load.set(on_load_prop);
        }
        if *on_error.peek() != on_error_prop {
            on_error.set(on_error_prop);
        }
        if *on_state_change.peek() != on_state_change_prop {
            on_state_change.set(on_state_change_prop);
        }
    }));
    use_context_provider(|| AvatarCtx { state, on_load, on_error, on_state_change });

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
    use_sync_explicit_id(img_id, &props.attributes);
    let src = props.src.cloned();
    let is_empty = src.trim().is_empty();
    let mut last_src = use_signal(|| src.clone());
    let (load_src, err_src) = (src.clone(), src.clone());

    use_effect(use_reactive!(|(src,)| {
        if src.trim().is_empty() {
            if !last_src.peek().is_empty() {
                last_src.set(String::new());
            }
            ctx.transition(AvatarState::Empty);
            return;
        }
        if *last_src.peek() != src {
            last_src.set(src.clone());
            ctx.transition(AvatarState::Loading);
        }
        let status = dom::check_image_complete(&img_id.cloned(), &src);
        match status {
            ImageLoadStatus::Loaded => ctx.transition(AvatarState::Loaded),
            ImageLoadStatus::Error => ctx.transition(AvatarState::Error),
            ImageLoadStatus::Pending | ImageLoadStatus::Unsupported => {}
        }
    }));

    let mut state_sig = ctx.state;
    use_drop(move || {
        if state_sig.try_peek().is_ok_and(|s| *s != AvatarState::Empty)
            && let Ok(mut st) = state_sig.try_write()
        {
            *st = AvatarState::Empty;
        }
    });

    if is_empty {
        return rsx! {};
    }
    let loaded = *ctx.state.read() == AvatarState::Loaded;
    let current_id = img_id.read().clone();
    let merged = merge_attributes(vec![
        vec![Attribute::new("id", current_id, None, false)],
        props.attributes,
    ]);

    rsx! {
        img {
            src: props.src,
            alt: props.alt,
            "data-slot": "avatar-image",
            hidden: !loaded,
            onload: move |_| {
                if props.src.peek().as_str() == load_src {
                    ctx.transition(AvatarState::Loaded);
                }
            },
            onerror: move |_| {
                if props.src.peek().as_str() == err_src {
                    ctx.transition(AvatarState::Error);
                }
            },
            ..merged,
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
