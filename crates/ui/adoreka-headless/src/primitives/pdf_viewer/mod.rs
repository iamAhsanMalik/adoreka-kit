//! Accessible headless PDF viewer state, keyboard navigation, and embedded viewport primitives.

mod controls;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

pub use controls::{
    NextPageTrigger, PrevPageTrigger, RotateTrigger, SidebarToggle, TriggerProps, Viewport,
    ViewportProps, ZoomInTrigger, ZoomOutTrigger,
};

/// Minimum supported zoom multiplier (`25%`).
pub const MIN_ZOOM: f64 = 0.25;
/// Maximum supported zoom multiplier (`400%`).
pub const MAX_ZOOM: f64 = 4.0;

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
    crate::core::sanitize::sanitize_resource_url(url)
}

/// Sanitizes a zoom multiplier, defaulting non-finite values (`NaN`/`Inf`) to `1.0` and clamping
/// to `[MIN_ZOOM, MAX_ZOOM]`.
#[must_use]
pub fn sanitize_zoom(zoom: f64) -> f64 {
    if zoom.is_finite() { zoom.clamp(MIN_ZOOM, MAX_ZOOM) } else { 1.0 }
}

fn is_managed_pdf_param(tok: &str) -> bool {
    tok.split_once('=').is_some_and(|(key, _)| {
        key.eq_ignore_ascii_case("page") || key.eq_ignore_ascii_case("zoom")
    })
}

/// Builds a PDF iframe URL with `#page={page}&zoom={zoom_percent}` merged cleanly into any
/// existing URL fragment so viewer parameters (such as `toolbar=0`) are preserved and stale
/// `page`/`zoom` values are replaced without creating duplicate `#` delimiters.
#[must_use]
pub fn build_pdf_frame_url(url: &str, page: usize, zoom_percent: u16) -> String {
    let (base, fragment) = url.split_once('#').unwrap_or((url, ""));
    let mut parts: Vec<String> = fragment
        .split('#')
        .flat_map(|seg| seg.split('&'))
        .filter(|tok| !tok.is_empty() && !is_managed_pdf_param(tok))
        .map(str::to_owned)
        .collect();
    parts.push(format!("page={}", page.max(1)));
    parts.push(format!("zoom={zoom_percent}"));
    format!("{base}#{}", parts.join("&"))
}

#[cfg(target_arch = "wasm32")]
fn is_editable_target() -> bool {
    let Some(el) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.active_element())
    else {
        return false;
    };
    let tag = el.tag_name();
    if tag.eq_ignore_ascii_case("INPUT")
        || tag.eq_ignore_ascii_case("TEXTAREA")
        || tag.eq_ignore_ascii_case("SELECT")
    {
        return true;
    }
    el.get_attribute("contenteditable").is_some_and(|v| !v.eq_ignore_ascii_case("false"))
}

#[cfg(not(target_arch = "wasm32"))]
const fn is_editable_target() -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
fn is_interactive_control_focused() -> bool {
    let Some(el) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.active_element())
    else {
        return false;
    };
    let tag = el.tag_name();
    if tag.eq_ignore_ascii_case("BUTTON")
        || tag.eq_ignore_ascii_case("A")
        || tag.eq_ignore_ascii_case("SUMMARY")
    {
        return true;
    }
    el.get_attribute("role").is_some_and(|role| {
        matches!(
            role.to_ascii_lowercase().as_str(),
            "slider"
                | "button"
                | "link"
                | "spinbutton"
                | "tab"
                | "menuitem"
                | "switch"
                | "checkbox"
                | "radio"
        )
    })
}

#[cfg(not(target_arch = "wasm32"))]
const fn is_interactive_control_focused() -> bool {
    false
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
        let cur = sanitize_zoom(*self.zoom.read());
        self.zoom.set(sanitize_zoom(cur + 0.25));
    }

    /// Decreases zoom by `25%` down to `25%`.
    pub fn zoom_out(&mut self) {
        let cur = sanitize_zoom(*self.zoom.read());
        self.zoom.set(sanitize_zoom(cur - 0.25));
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

    /// Returns zoom as an integer percentage (`25..=400`), defaulting non-finite values to `100`.
    pub fn zoom_percent(&self) -> u16 {
        (sanitize_zoom(*self.zoom.read()) * 100.0).round() as u16
    }

    /// Returns `true` when zoom is at or above [`MAX_ZOOM`].
    pub fn is_at_max_zoom(&self) -> bool {
        sanitize_zoom(*self.zoom.read()) >= MAX_ZOOM - f64::EPSILON
    }

    /// Returns `true` when zoom is at or below [`MIN_ZOOM`].
    pub fn is_at_min_zoom(&self) -> bool {
        sanitize_zoom(*self.zoom.read()) <= MIN_ZOOM + f64::EPSILON
    }
}

/// Returns the enclosing [`PdfViewerContext`].
pub fn use_pdf_viewer() -> PdfViewerContext {
    use_context::<PdfViewerContext>()
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Total pages in the document (reactively synced when updated).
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

/// Top-level PDF viewer container with keyboard page navigation (`PageUp`/`PageDown`/`Home`/`End`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let total_prop = props.total_pages.max(1);
    let mut page = use_signal(|| 1usize);
    let mut total_pages = use_signal(|| total_prop);
    let zoom = use_signal(|| 1.0f64);
    let rotation = use_signal(|| 0u16);
    let sidebar_open = use_signal(|| false);

    use_effect(use_reactive!(|(total_prop,)| {
        if *total_pages.peek() != total_prop {
            total_pages.set(total_prop);
            let clamped = (*page.peek()).clamp(1, total_prop);
            if *page.peek() != clamped {
                page.set(clamped);
            }
        }
    }));

    let mut ctx = use_context_provider(|| PdfViewerContext {
        page,
        total_pages,
        zoom,
        rotation,
        sidebar_open,
    });

    rsx! {
        section {
            aria_label: "PDF document viewer",
            "data-slot": "pdf-viewer",
            "data-fit-mode": props.fit_mode.as_str(),
            "data-view-mode": props.view_mode.as_str(),
            onkeydown: move |evt: KeyboardEvent| {
                let mods = evt.modifiers();
                if is_editable_target() || mods.ctrl() || mods.meta() || mods.alt() {
                    return;
                }
                match evt.key() {
                    Key::Named(NamedKey::PageDown) => {
                        evt.prevent_default();
                        ctx.next_page();
                    }
                    Key::Named(NamedKey::PageUp) => {
                        evt.prevent_default();
                        ctx.prev_page();
                    }
                    Key::Named(NamedKey::ArrowRight) if !is_interactive_control_focused() => {
                        evt.prevent_default();
                        ctx.next_page();
                    }
                    Key::Named(NamedKey::ArrowLeft) if !is_interactive_control_focused() => {
                        evt.prevent_default();
                        ctx.prev_page();
                    }
                    Key::Named(NamedKey::Home) if !is_interactive_control_focused() => {
                        evt.prevent_default();
                        ctx.go_to_page(1);
                    }
                    Key::Named(NamedKey::End) if !is_interactive_control_focused() => {
                        evt.prevent_default();
                        let last = *ctx.total_pages.read();
                        ctx.go_to_page(last);
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
