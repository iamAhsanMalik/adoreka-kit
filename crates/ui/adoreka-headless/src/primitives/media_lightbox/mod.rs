//! Headless media-lightbox modal primitive with keyboard gallery navigation.

mod item;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::sanitize::sanitize_resource_url;
use crate::core::{
    aria_bool, merge_attributes, use_escape_layer, use_focus_trap, use_outside_scroll_lock,
    use_unique_id,
};

pub use item::{LightboxItem, LightboxMediaKind};

#[cfg(target_arch = "wasm32")]
fn is_native_media_or_input_focused() -> bool {
    let Some(el) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.active_element())
    else {
        return false;
    };
    let tag = el.tag_name();
    tag.eq_ignore_ascii_case("VIDEO")
        || tag.eq_ignore_ascii_case("AUDIO")
        || tag.eq_ignore_ascii_case("INPUT")
        || tag.eq_ignore_ascii_case("TEXTAREA")
        || tag.eq_ignore_ascii_case("SELECT")
}

#[cfg(not(target_arch = "wasm32"))]
const fn is_native_media_or_input_focused() -> bool {
    false
}

/// Modal media viewer supporting images, video, audio, PDFs, archives, and code snippets.
#[component]
pub fn MediaLightbox(
    /// Controls whether the lightbox modal is open.
    open: bool,
    /// Ordered collection of media items.
    items: Vec<LightboxItem>,
    /// Zero-based index of the currently active item.
    #[props(default = 0)]
    active_index: usize,
    /// Called when the user closes the modal or presses Escape.
    #[props(default)]
    on_close: Option<EventHandler<()>>,
    /// Called with the target index on Prev/Next or arrow-key navigation.
    #[props(default)]
    on_change_index: Option<EventHandler<usize>>,
    /// Additional attributes forwarded to the dialog container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let title_id = use_unique_id()();
    let dialog_id = use_unique_id();
    let is_active = open && !items.is_empty();
    let mut open_sig = use_signal(|| is_active);
    let mut on_close_sig = use_signal(|| on_close);
    use_sync_explicit_id(dialog_id, &attributes);
    use_effect(use_reactive!(|(is_active, on_close)| {
        if *open_sig.peek() != is_active {
            open_sig.set(is_active);
        }
        if *on_close_sig.peek() != on_close {
            on_close_sig.set(on_close);
        }
    }));
    use_escape_layer(open_sig, move || {
        if open_sig()
            && let Some(handler) = *on_close_sig.peek()
        {
            handler.call(());
        }
    });
    use_focus_trap(dialog_id, open_sig);
    use_outside_scroll_lock(dialog_id, open_sig);
    if !is_active {
        return rsx! {};
    }
    let count = items.len();
    let idx = active_index.min(count - 1);
    let Some(item) = items.get(idx).cloned() else {
        return rsx! {};
    };
    let did = dialog_id.read().clone();
    let (has_prev, has_next) = (idx > 0, idx + 1 < count);
    let base_attrs = vec![
        Attribute::new("id", did, None, false),
        Attribute::new("role", "dialog", None, false),
        Attribute::new("tabindex", "-1", None, false),
        Attribute::new("aria-modal", aria_bool(true), None, false),
        Attribute::new("aria-labelledby", title_id.clone(), None, false),
        Attribute::new("data-kind", item.kind.as_str(), None, false),
    ];
    let merged_attrs = merge_attributes(vec![base_attrs, attributes]);

    rsx! {
        div {
            "data-slot": "media-lightbox-portal",
            onkeydown: move |evt| handle_nav_key(&evt, has_prev, has_next, idx, on_change_index),
            div {
                role: "presentation",
                "data-slot": "media-lightbox-backdrop",
                onclick: move |_| { if let Some(handler) = on_close { handler.call(()); } },
                // Escape dismissal is handled by dialog container and `use_escape_layer`.
                onkeydown: move |_| {},
            }
            div {
                "data-slot": "media-lightbox",
                onkeydown: move |evt: KeyboardEvent| {
                    // Desktop/Blitz fallback (`use_escape_layer` is wasm32-only).
                    #[cfg(not(target_arch = "wasm32"))]
                    if evt.key() == Key::Named(NamedKey::Escape) {
                        evt.prevent_default();
                        evt.stop_propagation();
                        if let Some(handler) = on_close {
                            handler.call(());
                        }
                    }
                    #[cfg(target_arch = "wasm32")]
                    let _ = evt;
                },
                ..merged_attrs,
                {render_lightbox_header(&item, title_id, on_close)}
                {render_lightbox_stage(&item, idx)}
                if count > 1 {
                    {render_lightbox_nav(idx, count, has_prev, has_next, on_change_index)}
                }
                if let Some(caption) = item.caption {
                    p { "data-slot": "media-lightbox-caption", {caption} }
                }
            }
        }
    }
}

fn handle_nav_key(
    evt: &KeyboardEvent,
    has_prev: bool,
    has_next: bool,
    idx: usize,
    on_change_index: Option<EventHandler<usize>>,
) {
    let mods = evt.modifiers();
    // Never hijack Space or arrow keys when native media controls or form inputs hold focus.
    if is_native_media_or_input_focused() || mods.ctrl() || mods.meta() || mods.alt() {
        return;
    }
    match evt.key() {
        Key::Named(NamedKey::ArrowLeft) if has_prev => {
            evt.prevent_default();
            if let Some(handler) = on_change_index {
                handler.call(idx - 1);
            }
        }
        Key::Named(NamedKey::ArrowRight) if has_next => {
            evt.prevent_default();
            if let Some(handler) = on_change_index {
                handler.call(idx + 1);
            }
        }
        _ => {}
    }
}

fn render_lightbox_header(
    item: &LightboxItem,
    title_id: String,
    on_close: Option<EventHandler<()>>,
) -> Element {
    let title_text = item.title.clone().unwrap_or_else(|| "Media preview".to_owned());
    rsx! {
        div {
            "data-slot": "media-lightbox-header",
            h2 { id: title_id, "data-slot": "media-lightbox-title", {title_text} }
            if let Some(href) = item.download_href.as_deref().and_then(sanitize_resource_url) {
                a { href, download: "", "data-slot": "media-lightbox-download", "Download" }
            }
            button {
                r#type: "button",
                "aria-label": "Close preview",
                "data-slot": "media-lightbox-close",
                onclick: move |_| {
                    if let Some(handler) = on_close {
                        handler.call(());
                    }
                },
                "×"
            }
        }
    }
}

fn render_lightbox_nav(
    idx: usize,
    count: usize,
    has_prev: bool,
    has_next: bool,
    on_change_index: Option<EventHandler<usize>>,
) -> Element {
    rsx! {
        div { "data-slot": "media-lightbox-nav",
            button {
                r#type: "button", disabled: !has_prev, "aria-label": "Previous item",
                "data-slot": "media-lightbox-prev",
                onclick: move |_| { if has_prev && let Some(h) = on_change_index { h.call(idx - 1); } },
                "Previous"
            }
            span { "data-slot": "media-lightbox-counter", "{idx + 1} / {count}" }
            button {
                r#type: "button", disabled: !has_next, "aria-label": "Next item",
                "data-slot": "media-lightbox-next",
                onclick: move |_| { if has_next && let Some(h) = on_change_index { h.call(idx + 1); } },
                "Next"
            }
        }
    }
}

fn render_lightbox_stage(item: &LightboxItem, idx: usize) -> Element {
    let alt_text = item.alt.clone().or_else(|| item.title.clone()).unwrap_or_default();
    let safe_src = sanitize_resource_url(&item.src);
    match item.kind {
        LightboxMediaKind::Image => rsx! {
            div {
                "data-slot": "media-lightbox-stage",
                if let Some(src) = safe_src {
                    img { src, alt: alt_text, "data-slot": "media-lightbox-image" }
                }
            }
        },
        LightboxMediaKind::Video => rsx! {
            div {
                "data-slot": "media-lightbox-stage",
                if let Some(src) = safe_src {
                    video { key: "{idx}", src, controls: true, "data-slot": "media-lightbox-video" }
                }
            }
        },
        LightboxMediaKind::Audio => rsx! {
            div {
                "data-slot": "media-lightbox-stage",
                if let Some(src) = safe_src {
                    audio { key: "{idx}", src, controls: true, "data-slot": "media-lightbox-audio" }
                }
            }
        },
        LightboxMediaKind::Pdf => rsx! {
            div {
                "data-slot": "media-lightbox-stage",
                if let Some(href) = safe_src {
                    a { href, "data-slot": "media-lightbox-pdf-link", "Open PDF" }
                }
            }
        },
        LightboxMediaKind::Code => rsx! {
            pre {
                "data-slot": "media-lightbox-code",
                code { {item.code_preview.clone().unwrap_or_else(|| item.src.clone())} }
            }
        },
        LightboxMediaKind::Archive => rsx! {
            ul {
                "data-slot": "media-lightbox-archive",
                for (name, size, is_dir) in &item.archive_entries {
                    li {
                        key: "{name}",
                        "data-dir": if *is_dir { "true" } else { "false" },
                        span { {name.clone()} }
                        span { {size.clone()} }
                    }
                }
            }
        },
    }
}
