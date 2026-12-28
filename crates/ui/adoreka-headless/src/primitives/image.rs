//! Progressive image primitive with loading and error fallback slots (WCAG 1.1.1).

use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{ImageLoadStatus, dom, merge_attributes, use_unique_id};

/// Current image loading lifecycle state emitted as `data-status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageStatus {
    /// Request in flight.
    #[default]
    Loading,
    /// Image loaded successfully.
    Loaded,
    /// Image failed to load.
    Error,
}

impl ImageStatus {
    /// Returns the `data-status` attribute token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Loading => "loading",
            Self::Loaded => "loaded",
            Self::Error => "error",
        }
    }
}

#[derive(Clone, Copy)]
struct ImageCtx {
    status: Signal<ImageStatus>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Img`], [`Loading`], and [`Fallback`] elements.
    pub children: Element,
}

/// Top-level image container tracking load status.
#[component]
pub fn Root(props: RootProps) -> Element {
    let status = use_signal(ImageStatus::default);
    use_context_provider(|| ImageCtx { status });
    rsx! {
        span {
            "data-slot": "image",
            "data-status": status.read().as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Img`].
#[derive(Props, Clone, PartialEq)]
pub struct ImgProps {
    /// Image URL or asset source.
    pub src: String,
    /// Required alternative text (WCAG 1.1.1; pass `""` for decorative images).
    pub alt: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Native `<img>` element wired to update the enclosing [`Root`] status on load/error.
#[component]
pub fn Img(props: ImgProps) -> Element {
    let mut ctx = use_context::<ImageCtx>();
    let img_id = use_unique_id();
    use_sync_explicit_id(img_id, &props.attributes);
    let src = props.src.clone();
    let mut last_src = use_signal(|| src.clone());
    let trimmed = src.trim();
    let safe_src = if trimmed.is_empty() {
        None
    } else {
        crate::core::sanitize::sanitize_resource_url(trimmed)
    };
    let is_invalid = safe_src.is_none();

    use_effect(use_reactive!(|(src, is_invalid)| {
        if is_invalid {
            if *last_src.peek() != src {
                last_src.set(src);
            }
            if *ctx.status.peek() != ImageStatus::Error {
                ctx.status.set(ImageStatus::Error);
            }
            return;
        }
        if *last_src.peek() != src {
            last_src.set(src.clone());
            ctx.status.set(ImageStatus::Loading);
        }
        match dom::check_image_complete(&img_id.cloned(), src.trim()) {
            ImageLoadStatus::Loaded => {
                if *ctx.status.peek() != ImageStatus::Loaded {
                    ctx.status.set(ImageStatus::Loaded);
                }
            }
            ImageLoadStatus::Error => {
                if *ctx.status.peek() != ImageStatus::Error {
                    ctx.status.set(ImageStatus::Error);
                }
            }
            ImageLoadStatus::Pending | ImageLoadStatus::Unsupported => {}
        }
    }));

    if is_invalid {
        return rsx! {};
    }
    let hidden = *ctx.status.read() == ImageStatus::Error;
    let merged = merge_attributes(vec![
        vec![Attribute::new("id", img_id.cloned(), None, false)],
        props.attributes,
    ]);
    rsx! {
        img {
            src: safe_src,
            alt: "{props.alt}",
            hidden: hidden,
            "data-slot": "image-img",
            onload: move |_| ctx.status.set(ImageStatus::Loaded),
            onerror: move |_| ctx.status.set(ImageStatus::Error),
            ..merged,
        }
    }
}

/// Props for [`Loading`].
#[derive(Props, Clone, PartialEq)]
pub struct LoadingProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Skeleton or placeholder content.
    pub children: Element,
}

/// Placeholder rendered only while status is [`ImageStatus::Loading`].
#[component]
pub fn Loading(props: LoadingProps) -> Element {
    let ctx = use_context::<ImageCtx>();
    if *ctx.status.read() != ImageStatus::Loading {
        return rsx! {};
    }
    rsx! { span { "data-slot": "image-loading", ..props.attributes, {props.children} } }
}

/// Props for [`Fallback`].
#[derive(Props, Clone, PartialEq)]
pub struct FallbackProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Fallback content.
    pub children: Element,
}

/// Fallback rendered only when status is [`ImageStatus::Error`].
#[component]
pub fn Fallback(props: FallbackProps) -> Element {
    let ctx = use_context::<ImageCtx>();
    if *ctx.status.read() != ImageStatus::Error {
        return rsx! {};
    }
    rsx! { span { "data-slot": "image-fallback", ..props.attributes, {props.children} } }
}
