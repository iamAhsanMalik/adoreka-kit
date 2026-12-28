//! Toolbar trigger buttons and embedded iframe viewport for `pdf_viewer`.

use dioxus::prelude::*;

use super::{build_pdf_frame_url, sanitize_pdf_url, use_pdf_viewer};
use crate::core::aria_bool;

/// Shared props for PDF viewer toolbar triggers.
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon or label.
    #[props(default)]
    pub children: Element,
}

/// Button navigating to the previous PDF page.
#[component]
pub fn PrevPageTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    let at_first = *ctx.page.read() <= 1;
    rsx! { button { r#type: "button", aria_label: "Previous page", disabled: at_first, "data-slot": "pdf-prev", onclick: move |_| ctx.prev_page(), ..props.attributes, {props.children} } }
}

/// Button navigating to the next PDF page.
#[component]
pub fn NextPageTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    let at_last = *ctx.page.read() >= *ctx.total_pages.read();
    rsx! { button { r#type: "button", aria_label: "Next page", disabled: at_last, "data-slot": "pdf-next", onclick: move |_| ctx.next_page(), ..props.attributes, {props.children} } }
}

/// Button zooming in by 25% (disabled at [`super::MAX_ZOOM`]).
#[component]
pub fn ZoomInTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    let at_max = ctx.is_at_max_zoom();
    rsx! { button { r#type: "button", aria_label: "Zoom in", disabled: at_max, "data-slot": "pdf-zoom-in", onclick: move |_| ctx.zoom_in(), ..props.attributes, {props.children} } }
}

/// Button zooming out by 25% (disabled at [`super::MIN_ZOOM`]).
#[component]
pub fn ZoomOutTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    let at_min = ctx.is_at_min_zoom();
    rsx! { button { r#type: "button", aria_label: "Zoom out", disabled: at_min, "data-slot": "pdf-zoom-out", onclick: move |_| ctx.zoom_out(), ..props.attributes, {props.children} } }
}

/// Button rotating pages clockwise by 90 degrees.
#[component]
pub fn RotateTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    rsx! { button { r#type: "button", aria_label: "Rotate clockwise", "data-slot": "pdf-rotate", onclick: move |_| ctx.rotate_cw(), ..props.attributes, {props.children} } }
}

/// Button toggling the thumbnail sidebar.
#[component]
pub fn SidebarToggle(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    let open = *ctx.sidebar_open.read();
    rsx! { button { r#type: "button", aria_label: "Toggle thumbnails", aria_pressed: aria_bool(open), "data-slot": "pdf-sidebar-toggle", onclick: move |_| ctx.toggle_sidebar(), ..props.attributes, {props.children} } }
}

/// Props for [`Viewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ViewportProps {
    /// Document URL sanitized via [`sanitize_pdf_url`].
    #[props(default)]
    pub src: Option<String>,
    /// Accessible title for the embedded PDF `<iframe>`.
    #[props(default = "PDF document".to_string())]
    pub title: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional fallback or custom canvas renderer.
    #[props(default)]
    pub children: Element,
}

/// Accessible PDF viewport rendering a sanitized embedded `<iframe>` alongside custom slots.
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    let ctx = use_pdf_viewer();
    let safe_src = props.src.as_deref().and_then(sanitize_pdf_url);
    let page = *ctx.page.read();
    let zoom = ctx.zoom_percent();
    let rot = *ctx.rotation.read();
    let frame_src = safe_src.as_ref().map(|url| build_pdf_frame_url(url, page, zoom));
    let frame_style = (rot != 0)
        .then(|| format!("transform: rotate({rot}deg); transform-origin: center center;"));
    rsx! {
        div {
            "data-slot": "pdf-viewport",
            "data-page": "{page}",
            "data-zoom": "{zoom}",
            "data-rotation": "{rot}",
            "data-src": safe_src.clone(),
            "data-empty": aria_bool(safe_src.is_none()),
            ..props.attributes,
            if let Some(iframe_url) = frame_src {
                iframe {
                    key: "{iframe_url}",
                    src: "{iframe_url}",
                    title: "{props.title}",
                    referrerpolicy: "no-referrer",
                    style: frame_style,
                    "data-rotation": "{rot}",
                    "data-slot": "pdf-frame",
                }
            }
            {props.children}
        }
    }
}
