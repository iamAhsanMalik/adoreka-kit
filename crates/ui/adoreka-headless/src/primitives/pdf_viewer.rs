//! Accessible headless PDF viewer state and toolbar primitives (zero `document::eval`).

use dioxus::prelude::*;

use crate::core::aria_bool;

/// Page scaling policy emitted as `data-fit-mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PdfFitMode {
    /// Fit page width to viewport.
    #[default]
    Width,
    /// Fit entire page inside viewport.
    Page,
    /// Render at actual 100% scale.
    Actual,
}

impl PdfFitMode {
    /// Returns the `data-fit-mode` token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Width => "width",
            Self::Page => "page",
            Self::Actual => "actual",
        }
    }
}

/// Document scrolling layout mode emitted as `data-view-mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PdfViewMode {
    /// Display one page at a time.
    #[default]
    Single,
    /// Continuous vertical scrolling.
    Continuous,
}

impl PdfViewMode {
    /// Returns the `data-view-mode` token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Continuous => "continuous",
        }
    }
}

/// Validates a PDF URL, permitting `http(s)`, `blob:`, and relative paths only.
pub fn sanitize_pdf_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let allowed = lower.starts_with("https://")
        || lower.starts_with("http://")
        || lower.starts_with("blob:")
        || trimmed.starts_with('/')
        || trimmed.starts_with("./");
    allowed.then(|| trimmed.to_string())
}

/// Reactive PDF viewer state returned by [`use_pdf_viewer`].
#[derive(Clone, Copy)]
pub struct PdfViewerContext {
    /// Current 1-based page number.
    pub page: Signal<usize>,
    /// Total number of pages.
    pub total_pages: Signal<usize>,
    /// Zoom scale multiplier (`0.25..=4.0`).
    pub zoom: Signal<f64>,
    /// Clockwise rotation in degrees (`0`, `90`, `180`, `270`).
    pub rotation: Signal<u16>,
    /// Thumbnail sidebar visibility.
    pub sidebar_open: Signal<bool>,
}

impl PdfViewerContext {
    /// Navigates to `target` clamped to `1..=total_pages`.
    pub fn go_to_page(&mut self, target: usize) {
        let total = (*self.total_pages.read()).max(1);
        self.page.set(target.clamp(1, total));
    }

    /// Advances to the next page.
    pub fn next_page(&mut self) {
        let next = *self.page.read() + 1;
        self.go_to_page(next);
    }

    /// Steps back to the previous page.
    pub fn prev_page(&mut self) {
        let cur = *self.page.read();
        self.go_to_page(cur.saturating_sub(1));
    }

    /// Increases zoom by `25%` up to `400%`.
    pub fn zoom_in(&mut self) {
        let z = (*self.zoom.read() + 0.25).clamp(0.25, 4.0);
        self.zoom.set(z);
    }

    /// Decreases zoom by `25%` down to `25%`.
    pub fn zoom_out(&mut self) {
        let z = (*self.zoom.read() - 0.25).clamp(0.25, 4.0);
        self.zoom.set(z);
    }

    /// Resets zoom to `100%`.
    pub fn reset_zoom(&mut self) {
        self.zoom.set(1.0);
    }

    /// Rotates the document 90 degrees clockwise.
    pub fn rotate_cw(&mut self) {
        let next = (*self.rotation.read() + 90) % 360;
        self.rotation.set(next);
    }

    /// Toggles the thumbnail sidebar.
    pub fn toggle_sidebar(&mut self) {
        let next = !*self.sidebar_open.read();
        self.sidebar_open.set(next);
    }

    /// Returns zoom as an integer percentage (`25..=400`).
    pub fn zoom_percent(&self) -> u16 {
        ((*self.zoom.read()) * 100.0).round() as u16
    }
}

/// Returns the enclosing [`PdfViewerContext`].
pub fn use_pdf_viewer() -> PdfViewerContext {
    use_context::<PdfViewerContext>()
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Total pages in the document.
    #[props(default = 1)]
    pub total_pages: usize,
    /// Fit mode token.
    #[props(default)]
    pub fit_mode: PdfFitMode,
    /// View layout mode token.
    #[props(default)]
    pub view_mode: PdfViewMode,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Toolbar and viewport children.
    pub children: Element,
}

/// Top-level PDF viewer container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let page = use_signal(|| 1usize);
    let total_pages = use_signal(|| props.total_pages.max(1));
    let zoom = use_signal(|| 1.0f64);
    let rotation = use_signal(|| 0u16);
    let sidebar_open = use_signal(|| false);
    use_context_provider(|| PdfViewerContext { page, total_pages, zoom, rotation, sidebar_open });
    rsx! {
        section {
            aria_label: "PDF document viewer",
            "data-slot": "pdf-viewer",
            "data-fit-mode": props.fit_mode.as_str(),
            "data-view-mode": props.view_mode.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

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
    rsx! { button { r#type: "button", aria_label: "Previous page", "data-slot": "pdf-prev", onclick: move |_| ctx.prev_page(), ..props.attributes, {props.children} } }
}

/// Button navigating to the next PDF page.
#[component]
pub fn NextPageTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    rsx! { button { r#type: "button", aria_label: "Next page", "data-slot": "pdf-next", onclick: move |_| ctx.next_page(), ..props.attributes, {props.children} } }
}

/// Button zooming in by 25%.
#[component]
pub fn ZoomInTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    rsx! { button { r#type: "button", aria_label: "Zoom in", "data-slot": "pdf-zoom-in", onclick: move |_| ctx.zoom_in(), ..props.attributes, {props.children} } }
}

/// Button zooming out by 25%.
#[component]
pub fn ZoomOutTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_pdf_viewer();
    rsx! { button { r#type: "button", aria_label: "Zoom out", "data-slot": "pdf-zoom-out", onclick: move |_| ctx.zoom_out(), ..props.attributes, {props.children} } }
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
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional fallback or custom canvas renderer.
    #[props(default)]
    pub children: Element,
}

/// Accessible PDF viewport exposing page, zoom, and rotation attributes.
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    let ctx = use_pdf_viewer();
    let safe_src = props.src.as_deref().and_then(sanitize_pdf_url);
    let page = *ctx.page.read();
    let zoom = ctx.zoom_percent();
    let rot = *ctx.rotation.read();
    rsx! {
        div {
            "data-slot": "pdf-viewport",
            "data-page": "{page}",
            "data-zoom": "{zoom}",
            "data-rotation": "{rot}",
            "data-src": safe_src,
            ..props.attributes,
            {props.children}
        }
    }
}
