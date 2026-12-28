//! Accessible chat message scroller primitives (`role="log"`, scroll tracking, jump-to-bottom).

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{aria_bool, dom, merge_attributes, use_unique_id};

/// Returns `true` when scroll position is within `threshold` pixels of the bottom edge.
pub fn is_at_bottom(
    scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
    threshold: f64,
) -> bool {
    let remaining = scroll_height - (scroll_top + client_height);
    remaining <= threshold.max(0.0)
}

#[cfg(target_arch = "wasm32")]
fn read_scroll_metrics(id: &str) -> Option<(f64, f64, f64)> {
    let el = web_sys::window()?.document()?.get_element_by_id(id)?;
    Some((f64::from(el.scroll_top()), f64::from(el.client_height()), f64::from(el.scroll_height())))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_scroll_metrics(_id: &str) -> Option<(f64, f64, f64)> {
    None
}

#[cfg(target_arch = "wasm32")]
fn scroll_element_to_bottom(id: &str) {
    if let Some(el) =
        web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id))
    {
        el.set_scroll_top(el.scroll_height());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn scroll_element_to_bottom(_id: &str) {}

fn sanitize_threshold(value: f64) -> f64 {
    if value.is_finite() { value.max(0.0) } else { 24.0 }
}

#[derive(Clone, Copy)]
struct ScrollerCtx {
    at_bottom: Signal<bool>,
    viewport_id: Signal<String>,
    threshold: Signal<f64>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Initial stick-to-bottom state.
    #[props(default = true)]
    pub default_at_bottom: bool,
    /// Distance in pixels from the bottom edge still considered "at bottom".
    #[props(default = 24.0)]
    pub threshold: f64,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Viewport`] and [`JumpToBottom`] elements.
    pub children: Element,
}

/// Top-level message scroller container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let at_bottom = use_signal(|| props.default_at_bottom);
    let viewport_id = use_unique_id();
    let threshold_prop = sanitize_threshold(props.threshold);
    let mut threshold = use_signal(|| threshold_prop);
    use_effect(use_reactive!(|(threshold_prop,)| {
        if (*threshold.peek() - threshold_prop).abs() > f64::EPSILON {
            threshold.set(threshold_prop);
        }
    }));
    use_context_provider(|| ScrollerCtx { at_bottom, viewport_id, threshold });
    rsx! {
        div {
            "data-slot": "message-scroller",
            "data-at-bottom": aria_bool(*at_bottom.read()),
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
    /// Child [`List`] element.
    pub children: Element,
}

/// Scrollable viewport container tracking `at_bottom` state on scroll events.
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    let mut ctx = use_context::<ScrollerCtx>();
    use_sync_explicit_id(ctx.viewport_id, &props.attributes);
    let vid = ctx.viewport_id.read().clone();
    let merged = merge_attributes(vec![
        vec![Attribute::new("style", "overflow-y: auto;", None, false)],
        props.attributes,
    ]);
    rsx! {
        div {
            id: "{vid}",
            "data-slot": "message-scroller-viewport",
            onscroll: move |_| {
                let id = ctx.viewport_id.peek().clone();
                if let Some((top, client_h, scroll_h)) = read_scroll_metrics(&id) {
                    let threshold = *ctx.threshold.peek();
                    let bottom = is_at_bottom(top, client_h, scroll_h, threshold);
                    if *ctx.at_bottom.peek() != bottom {
                        ctx.at_bottom.set(bottom);
                    }
                }
            },
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Accessible log region label.
    #[props(default = "Conversation messages".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Message entries.
    pub children: Element,
}

/// Live-updating message log (`role="log"`, `aria-live="polite"`) that auto-scrolls when pinned.
#[component]
pub fn List(props: ListProps) -> Element {
    let ctx = use_context::<ScrollerCtx>();
    let mut pending_scroll = use_hook(|| CopyValue::new(None::<dom::TimeoutGuard>));
    use_effect(move || {
        let bottom = *ctx.at_bottom.read();
        let id = ctx.viewport_id.read().clone();
        if bottom {
            scroll_element_to_bottom(&id);
            if !id.is_empty()
                && let Some(guard) = dom::schedule_timeout(0, move || {
                    if ctx.at_bottom.try_peek().is_ok_and(|pinned| *pinned) {
                        scroll_element_to_bottom(&id);
                    }
                })
                && let Ok(mut slot) = pending_scroll.try_write()
            {
                *slot = Some(guard);
            }
        } else if let Ok(mut slot) = pending_scroll.try_write() {
            drop(slot.take());
        }
    });
    use_drop(move || {
        if let Ok(mut slot) = pending_scroll.try_write() {
            drop(slot.take());
        }
    });
    rsx! {
        div {
            role: "log",
            aria_label: "{props.aria_label}",
            aria_live: "polite",
            aria_relevant: "additions",
            "data-slot": "message-scroller-list",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`JumpToBottom`].
#[derive(Props, Clone, PartialEq)]
pub struct JumpToBottomProps {
    /// Accessible button label.
    #[props(default = "Jump to latest messages".to_string())]
    pub aria_label: String,
    /// Callback invoked when clicked.
    #[props(default)]
    pub on_jump: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Button scrolling the [`Viewport`] back to the bottom of the message log.
#[component]
pub fn JumpToBottom(props: JumpToBottomProps) -> Element {
    let mut ctx = use_context::<ScrollerCtx>();
    let show = !*ctx.at_bottom.read();
    let base_attrs = vec![Attribute::new("tabindex", if show { "0" } else { "-1" }, None, false)];
    let merged = merge_attributes(vec![base_attrs, props.attributes]);
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            aria_hidden: (!show).then_some("true"),
            disabled: !show,
            "data-slot": "message-scroller-jump",
            "data-visible": aria_bool(show),
            onclick: move |_| {
                if !show {
                    return;
                }
                let id = ctx.viewport_id.peek().clone();
                scroll_element_to_bottom(&id);
                ctx.at_bottom.set(true);
                props.on_jump.call(());
            },
            ..merged,
            {props.children}
        }
    }
}
