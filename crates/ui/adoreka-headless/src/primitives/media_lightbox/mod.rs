//! Headless media-lightbox modal primitive with keyboard gallery navigation.

mod item;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    aria_bool, use_escape_layer, use_focus_trap, use_outside_scroll_lock, use_unique_id,
};

pub use item::{LightboxItem, LightboxMediaKind};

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
    let mut open_sig = use_signal(|| open);
    use_effect(use_reactive!(|(open,)| {
        if *open_sig.peek() != open {
            open_sig.set(open);
        }
    }));
    use_escape_layer(open_sig, move || {
        if open_sig()
            && let Some(handler) = on_close
        {
            handler.call(());
        }
    });
    use_focus_trap(dialog_id, open_sig);
    use_outside_scroll_lock(dialog_id, open_sig);
    if !open || items.is_empty() {
        return rsx! {};
    }
    let did = dialog_id.read().clone();

    let count = items.len();
    let idx = active_index.min(count - 1);
    let Some(item) = items.get(idx).cloned() else {
        return rsx! {};
    };
    let title_text = item.title.clone().unwrap_or_else(|| "Media preview".to_owned());
    let has_prev = idx > 0;
    let has_next = idx + 1 < count;

    rsx! {
        div {
            "data-slot": "media-lightbox-portal",
            onkeydown: move |evt| match evt.key() {
                Key::Named(NamedKey::Escape) => {
                    evt.prevent_default();
                    if let Some(handler) = on_close {
                        handler.call(());
                    }
                }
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
            },
            div {
                role: "presentation",
                "data-slot": "media-lightbox-backdrop",
                onclick: move |_| {
                    if let Some(handler) = on_close {
                        handler.call(());
                    }
                },
                onkeydown: move |evt| {
                    if evt.key() == Key::Named(NamedKey::Escape) {
                        evt.prevent_default();
                        if let Some(handler) = on_close {
                            handler.call(());
                        }
                    }
                },
            }
            div {
                id: "{did}",
                role: "dialog",
                aria_modal: aria_bool(true),
                aria_labelledby: title_id.clone(),
                "data-slot": "media-lightbox",
                "data-kind": item.kind.as_str(),
                ..attributes,
                div {
                    "data-slot": "media-lightbox-header",
                    h2 { id: title_id, "data-slot": "media-lightbox-title", {title_text} }
                    if let Some(href) = item.download_href.clone() {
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
                {render_lightbox_stage(&item)}
                if count > 1 {
                    div {
                        "data-slot": "media-lightbox-nav",
                        button {
                            r#type: "button",
                            disabled: !has_prev,
                            "aria-label": "Previous item",
                            "data-slot": "media-lightbox-prev",
                            onclick: move |_| {
                                if has_prev && let Some(handler) = on_change_index {
                                    handler.call(idx - 1);
                                }
                            },
                            "Previous"
                        }
                        span { "data-slot": "media-lightbox-counter", "{idx + 1} / {count}" }
                        button {
                            r#type: "button",
                            disabled: !has_next,
                            "aria-label": "Next item",
                            "data-slot": "media-lightbox-next",
                            onclick: move |_| {
                                if has_next && let Some(handler) = on_change_index {
                                    handler.call(idx + 1);
                                }
                            },
                            "Next"
                        }
                    }
                }
                if let Some(caption) = item.caption {
                    p { "data-slot": "media-lightbox-caption", {caption} }
                }
            }
        }
    }
}

fn render_lightbox_stage(item: &LightboxItem) -> Element {
    let alt_text = item.alt.clone().or_else(|| item.title.clone()).unwrap_or_default();
    match item.kind {
        LightboxMediaKind::Image => rsx! {
            div {
                "data-slot": "media-lightbox-stage",
                img { src: item.src.clone(), alt: alt_text, "data-slot": "media-lightbox-image" }
            }
        },
        LightboxMediaKind::Video => rsx! {
            div {
                "data-slot": "media-lightbox-stage",
                video { src: item.src.clone(), controls: true, "data-slot": "media-lightbox-video" }
            }
        },
        LightboxMediaKind::Audio => rsx! {
            div {
                "data-slot": "media-lightbox-stage",
                audio { src: item.src.clone(), controls: true, "data-slot": "media-lightbox-audio" }
            }
        },
        LightboxMediaKind::Pdf => rsx! {
            div {
                "data-slot": "media-lightbox-stage",
                a { href: item.src.clone(), "data-slot": "media-lightbox-pdf-link", "Open PDF" }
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
