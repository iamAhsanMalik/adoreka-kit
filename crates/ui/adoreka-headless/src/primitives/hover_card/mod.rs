//! Non-modal hover/focus card primitives (`Trigger` + `Popup`) with hoverable popup,
//! LIFO Escape dismissal, and viewport-aware floating placement.

mod parts;

use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::dom::{self, TimeoutGuard};
use crate::core::{aria_bool, merge_attributes, use_controlled, use_unique_id};

pub use parts::{Popup, PopupProps};

#[derive(Clone, Copy)]
pub(super) struct HoverCardCtx {
    pub(super) open: Memo<bool>,
    pub(super) set_open: Callback<bool>,
    pub(super) disabled: ReadSignal<bool>,
    pub(super) close_delay_ms: Signal<u32>,
    pub(super) close_timer: CopyValue<Option<TimeoutGuard>>,
    pub(super) trigger_id: Signal<String>,
    pub(super) popup_id: Signal<String>,
    pub(super) trigger_hovered: Signal<bool>,
    pub(super) popup_hovered: Signal<bool>,
    pub(super) focused: Signal<bool>,
    pub(super) popup_focused: Signal<bool>,
}

impl HoverCardCtx {
    pub(super) fn is_engaged(self) -> bool {
        *self.trigger_hovered.peek()
            || *self.popup_hovered.peek()
            || *self.focused.peek()
            || *self.popup_focused.peek()
    }

    pub(super) fn sync_open(self) {
        let should_open = !(self.disabled)() && self.is_engaged();
        if should_open != (self.open)() {
            self.set_open.call(should_open);
        }
    }

    pub(super) fn cancel_close(mut self) {
        if let Ok(mut slot) = self.close_timer.try_write() {
            *slot = None;
        }
    }

    pub(super) fn schedule_close(mut self) {
        if (self.disabled)() {
            self.cancel_close();
            if (self.open)() {
                self.set_open.call(false);
            }
            return;
        }
        if self.is_engaged() {
            self.cancel_close();
            return;
        }
        let delay = *self.close_delay_ms.peek();
        if delay == 0 {
            self.cancel_close();
            self.sync_open();
            return;
        }
        if let Some(guard) = dom::schedule_timeout(delay, move || {
            let still_active = self.trigger_hovered.try_peek().is_ok_and(|v| *v)
                || self.popup_hovered.try_peek().is_ok_and(|v| *v)
                || self.focused.try_peek().is_ok_and(|v| *v)
                || self.popup_focused.try_peek().is_ok_and(|v| *v);
            if !still_active && (self.open)() {
                self.set_open.call(false);
            }
        }) {
            if let Ok(mut slot) = self.close_timer.try_write() {
                *slot = Some(guard);
            }
        } else {
            self.sync_open();
        }
    }

    pub(super) fn dismiss_immediately(mut self) {
        self.cancel_close();
        self.trigger_hovered.set(false);
        self.popup_hovered.set(false);
        self.focused.set(false);
        self.popup_focused.set(false);
        if (self.open)() {
            self.set_open.call(false);
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled open state.
    pub open: ReadSignal<Option<bool>>,
    /// Default open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Disables hover/focus opening.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Hoverable close grace period in milliseconds (WCAG 1.4.13).
    #[props(default = 200)]
    pub close_delay_ms: u32,
    /// Callback invoked when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Top-level hover card container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let delay_prop = props.close_delay_ms;
    let mut close_delay_ms = use_signal(|| delay_prop);
    use_effect(use_reactive!(|(delay_prop,)| {
        if *close_delay_ms.peek() != delay_prop {
            close_delay_ms.set(delay_prop);
        }
    }));
    let close_timer = use_hook(|| CopyValue::new(None::<TimeoutGuard>));
    let trigger_id = use_unique_id();
    let popup_id = use_unique_id();
    let trigger_hovered = use_signal(|| false);
    let popup_hovered = use_signal(|| false);
    let focused = use_signal(|| false);
    let popup_focused = use_signal(|| false);
    use_context_provider(|| HoverCardCtx {
        open,
        set_open,
        disabled: props.disabled,
        close_delay_ms,
        close_timer,
        trigger_id,
        popup_id,
        trigger_hovered,
        popup_hovered,
        focused,
        popup_focused,
    });

    let is_open = open();
    let is_disabled = (props.disabled)();
    rsx! {
        span {
            "data-slot": "hover-card",
            "data-state": if is_open { "open" } else { "closed" },
            "data-disabled": aria_bool(is_disabled),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Interactive trigger content.
    pub children: Element,
}

/// Trigger revealing [`Popup`] on hover or keyboard focus.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<HoverCardCtx>();
    use_sync_explicit_id(ctx.trigger_id, &props.attributes);
    let is_open = (ctx.open)();
    let tid = ctx.trigger_id.read().clone();
    let pid = ctx.popup_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", tid, None, false)], props.attributes]);

    rsx! {
        button {
            r#type: "button",
            aria_expanded: aria_bool(is_open),
            aria_controls: is_open.then_some(pid.clone()),
            aria_describedby: is_open.then_some(pid),
            "data-slot": "hover-card-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onpointerenter: move |_| {
                ctx.cancel_close();
                ctx.trigger_hovered.set(true);
                ctx.sync_open();
            },
            onmouseenter: move |_| {
                ctx.cancel_close();
                ctx.trigger_hovered.set(true);
                ctx.sync_open();
            },
            onpointerleave: move |_| {
                ctx.trigger_hovered.set(false);
                ctx.schedule_close();
            },
            onmouseleave: move |_| {
                ctx.trigger_hovered.set(false);
                ctx.schedule_close();
            },
            onfocus: move |_| {
                ctx.cancel_close();
                ctx.focused.set(true);
                ctx.sync_open();
            },
            onfocusin: move |_| {
                ctx.cancel_close();
                ctx.focused.set(true);
                ctx.sync_open();
            },
            onblur: move |_| {
                ctx.focused.set(false);
                ctx.schedule_close();
            },
            onfocusout: move |_| {
                ctx.focused.set(false);
                ctx.schedule_close();
            },
            ..merged,
            {props.children}
        }
    }
}
