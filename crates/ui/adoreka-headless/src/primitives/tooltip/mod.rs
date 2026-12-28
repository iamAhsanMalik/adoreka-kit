//! Accessible tooltip primitives (`role="tooltip"`, `aria-describedby`, Escape dismissal).

mod parts;

#[cfg(not(target_arch = "wasm32"))]
use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::{AttributeValue, ListenerCallback};

use crate::core::attributes::use_sync_explicit_id;
use crate::core::dom::{self, TimeoutGuard};
use crate::core::{aria_bool, merge_attributes, use_controlled, use_unique_id};

pub use parts::{Popup, PopupProps};

/// Alias matching Radix/shadcn naming (`Tooltip::Content`).
pub use Popup as Content;

#[derive(Clone, Copy)]
pub(super) struct TooltipCtx {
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
}

impl TooltipCtx {
    pub(super) fn sync_open(self) {
        let should_open = !(self.disabled)()
            && (*self.trigger_hovered.peek() || *self.popup_hovered.peek() || *self.focused.peek());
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
        if *self.trigger_hovered.peek() || *self.popup_hovered.peek() || *self.focused.peek() {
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
                || self.focused.try_peek().is_ok_and(|v| *v);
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
        if (self.open)() {
            self.set_open.call(false);
        }
    }
}

fn make_listener<Data, F>(name: &'static str, mut handler: F) -> Attribute
where
    Data: for<'a> From<&'a dioxus::html::PlatformEventData> + 'static,
    F: FnMut(Event<Data>) + 'static,
{
    let cb = ListenerCallback::new(move |event: Event<dioxus::html::PlatformEventData>| {
        handler(event.map(|data| Data::from(data)));
    });
    Attribute::new(name, AttributeValue::Listener(cb.erase()), None, false)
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
    #[props(default = 150)]
    pub close_delay_ms: u32,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Top-level tooltip container coordinating hover/focus visibility and ARIA wiring.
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

    use_context_provider(|| TooltipCtx {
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
    });

    let is_open = open();
    let is_disabled = (props.disabled)();
    rsx! {
        span {
            "data-slot": "tooltip",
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
    /// Optional custom element renderer receiving merged ARIA/slot/event attributes.
    #[props(default)]
    pub r#as: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label or icon content.
    pub children: Element,
}

fn build_trigger_listeners(mut ctx: TooltipCtx) -> Vec<Attribute> {
    let base = vec![
        make_listener::<PointerData, _>("onpointerenter", move |_| {
            ctx.cancel_close();
            ctx.trigger_hovered.set(true);
            ctx.sync_open();
        }),
        make_listener::<PointerData, _>("onpointerleave", move |_| {
            ctx.trigger_hovered.set(false);
            ctx.schedule_close();
        }),
        make_listener::<FocusData, _>("onfocus", move |_| {
            ctx.cancel_close();
            ctx.focused.set(true);
            ctx.sync_open();
        }),
        make_listener::<FocusData, _>("onblur", move |_| {
            ctx.focused.set(false);
            ctx.schedule_close();
        }),
    ];
    #[cfg(target_arch = "wasm32")]
    {
        base
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut listeners = base;
        listeners.push(make_listener::<KeyboardData, _>("onkeydown", move |evt: KeyboardEvent| {
            if matches!(evt.key(), Key::Named(NamedKey::Escape)) {
                evt.prevent_default();
                evt.stop_propagation();
                ctx.dismiss_immediately();
            }
        }));
        listeners
    }
}

/// Focusable trigger button displaying the tooltip on pointer enter or keyboard focus.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<TooltipCtx>();
    use_sync_explicit_id(ctx.trigger_id, &props.attributes);
    let is_open = (ctx.open)();
    let tid = ctx.trigger_id.read().clone();
    let pid = ctx.popup_id.read().clone();
    let mut base_attrs = vec![Attribute::new("id", tid, None, false)];
    if is_open {
        base_attrs.push(Attribute::new("aria-describedby", pid, None, false));
    }
    if let Some(render) = props.r#as {
        base_attrs.push(Attribute::new("data-slot", "tooltip-trigger", None, false));
        base_attrs.push(Attribute::new(
            "data-state",
            if is_open { "open" } else { "closed" },
            None,
            false,
        ));
        base_attrs.extend(build_trigger_listeners(ctx));
        let merged = merge_attributes(vec![base_attrs, props.attributes]);
        return render.call(merged);
    }
    let merged = merge_attributes(vec![base_attrs, props.attributes]);

    rsx! {
        button {
            r#type: "button",
            "data-slot": "tooltip-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onpointerenter: move |_| {
                ctx.cancel_close();
                ctx.trigger_hovered.set(true);
                ctx.sync_open();
            },
            onpointerleave: move |_| {
                ctx.trigger_hovered.set(false);
                ctx.schedule_close();
            },
            onfocus: move |_| {
                ctx.cancel_close();
                ctx.focused.set(true);
                ctx.sync_open();
            },
            onblur: move |_| {
                ctx.focused.set(false);
                ctx.schedule_close();
            },
            onkeydown: move |evt: KeyboardEvent| {
                #[cfg(not(target_arch = "wasm32"))]
                if matches!(evt.key(), Key::Named(NamedKey::Escape)) {
                    evt.prevent_default();
                    evt.stop_propagation();
                    ctx.dismiss_immediately();
                }
                #[cfg(target_arch = "wasm32")]
                let _ = (evt, ctx);
            },
            ..merged,
            {props.children}
        }
    }
}
