//! Accessible tooltip primitives (`role="tooltip"`, `aria-describedby`, Escape dismissal).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::dom::{self, TimeoutGuard};
use crate::core::{
    ContentAlign, ContentSide, FloatingOptions, aria_bool, data_flag, merge_attributes,
    use_controlled, use_escape_layer, use_floating, use_unique_id,
};

#[derive(Clone, Copy)]
struct TooltipCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,
    close_delay_ms: Signal<u32>,
    close_timer: CopyValue<Option<TimeoutGuard>>,
    trigger_id: Signal<String>,
    popup_id: Signal<String>,
    trigger_hovered: Signal<bool>,
    popup_hovered: Signal<bool>,
    focused: Signal<bool>,
}

impl TooltipCtx {
    fn sync_open(self) {
        let should_open = !(self.disabled)()
            && (*self.trigger_hovered.peek() || *self.popup_hovered.peek() || *self.focused.peek());
        if should_open != (self.open)() {
            self.set_open.call(should_open);
        }
    }

    fn cancel_close(mut self) {
        if let Ok(mut slot) = self.close_timer.try_write() {
            *slot = None;
        }
    }

    fn schedule_close(mut self) {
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

    fn dismiss_immediately(mut self) {
        self.cancel_close();
        self.trigger_hovered.set(false);
        self.popup_hovered.set(false);
        self.focused.set(false);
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
    /// Optional custom element renderer receiving merged ARIA/slot attributes.
    #[props(default)]
    pub r#as: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label or icon content.
    pub children: Element,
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
            onblur: move |_| {
                ctx.focused.set(false);
                ctx.schedule_close();
            },
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Preferred side relative to the trigger.
    #[props(default)]
    pub side: ContentSide,
    /// Alignment along the trigger axis.
    #[props(default)]
    pub align: ContentAlign,
    /// Offset gap between trigger and tooltip in pixels.
    #[props(default = 6.0)]
    pub side_offset: f64,
    /// Automatically flip/shift within the viewport using `use_floating` on `wasm32`.
    #[props(default = true)]
    pub auto_position: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tooltip copy.
    pub children: Element,
}

/// Floating tooltip bubble (`role="tooltip"`) dismissible via Escape.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let mut ctx = use_context::<TooltipCtx>();
    use_sync_explicit_id(ctx.popup_id, &props.attributes);
    let auto_pos_prop = props.auto_position;
    let mut auto_pos = use_signal(|| auto_pos_prop);
    use_effect(use_reactive!(|(auto_pos_prop,)| {
        if *auto_pos.peek() != auto_pos_prop {
            auto_pos.set(auto_pos_prop);
        }
    }));
    let float_open = use_memo(move || *auto_pos.read() && (ctx.open)());
    let floating = use_floating(
        float_open,
        ctx.trigger_id,
        ctx.popup_id,
        FloatingOptions {
            side: props.side,
            align: props.align,
            side_offset: props.side_offset,
            ..FloatingOptions::default()
        },
    );
    use_escape_layer(ctx.open, move || {
        ctx.dismiss_immediately();
    });

    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    let placement = if props.auto_position { floating.read().clone() } else { None };
    let (side_attr, align_attr, style_attr) = match placement {
        Some(pos) => (pos.side.as_str(), pos.align.as_str(), Some(pos.style)),
        None => (props.side.as_str(), props.align.as_str(), None),
    };

    let mut base_attrs = vec![Attribute::new("id", pid, None, false)];
    if let Some(st) = style_attr {
        base_attrs.push(Attribute::new("style", st, None, false));
    }
    let merged = merge_attributes(vec![base_attrs, props.attributes]);

    rsx! {
        div {
            role: "tooltip",
            "data-slot": "tooltip-popup",
            "data-state": "open",
            "data-open": data_flag(true),
            "data-side": side_attr,
            "data-align": align_attr,
            onpointerenter: move |_| {
                ctx.cancel_close();
                ctx.popup_hovered.set(true);
                ctx.sync_open();
            },
            onmouseenter: move |_| {
                ctx.cancel_close();
                ctx.popup_hovered.set(true);
                ctx.sync_open();
            },
            onpointerleave: move |_| {
                ctx.popup_hovered.set(false);
                ctx.schedule_close();
            },
            onmouseleave: move |_| {
                ctx.popup_hovered.set(false);
                ctx.schedule_close();
            },
            onkeydown: move |evt: KeyboardEvent| {
                if matches!(evt.key(), Key::Named(NamedKey::Escape)) {
                    evt.prevent_default();
                    evt.stop_propagation();
                    ctx.dismiss_immediately();
                }
            },
            ..merged,
            {props.children}
        }
    }
}

/// Alias matching Radix/shadcn naming (`Tooltip::Content`).
pub use Popup as Content;
