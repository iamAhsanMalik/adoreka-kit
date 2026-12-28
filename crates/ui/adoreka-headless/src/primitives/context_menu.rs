//! Accessible right-click context menu primitives (`role="menu"`, viewport clamping).

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::dom::{self, TimeoutGuard};
use crate::core::{
    RovingState, aria_bool, data_flag, merge_attributes, use_animated_open, use_controlled,
    use_escape_layer, use_floating_point, use_outside_dismiss_when, use_outside_scroll_lock,
    use_roving_state, use_unique_id,
};

#[derive(Clone, Copy)]
struct ContextMenuCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,
    roving_loop: Signal<bool>,
    position: Signal<(f64, f64)>,
    trigger_id: Signal<String>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    popup_id: Signal<String>,
    roving: RovingState,
    pending_focus_first: Signal<bool>,
}

impl ContextMenuCtx {
    fn close_and_restore_focus(self) {
        if (self.open)() {
            self.set_open.call(false);
        }
        let mounted = self.trigger_mounted.try_peek().ok().and_then(|g| g.clone());
        let tid = self.trigger_id.try_peek().ok().map(|s| s.clone()).unwrap_or_default();
        dom::focus_mounted(mounted, &tid);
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
    /// Disables opening and activating menu items.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Wraps roving arrow-key navigation at menu boundaries when `true`.
    #[props(default = true)]
    pub roving_loop: bool,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Top-level context menu container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let position = use_signal(|| (0.0_f64, 0.0_f64));
    let root_id = use_unique_id();
    use_sync_explicit_id(root_id, &props.attributes);
    let trigger_id = use_unique_id();
    let trigger_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let popup_id = use_unique_id();
    let roving = use_roving_state(0);
    let pending_focus_first = use_signal(|| false);

    let roving_loop_prop = props.roving_loop;
    let mut roving_loop = use_signal(|| roving_loop_prop);
    use_effect(use_reactive!(|(roving_loop_prop,)| {
        if *roving_loop.peek() != roving_loop_prop {
            roving_loop.set(roving_loop_prop);
        }
    }));

    let ctx = ContextMenuCtx {
        open,
        set_open,
        disabled: props.disabled,
        roving_loop,
        position,
        trigger_id,
        trigger_mounted,
        popup_id,
        roving,
        pending_focus_first,
    };
    use_context_provider(|| ctx);
    use_outside_dismiss_when(root_id, open, move || {
        if open() {
            set_open.call(false);
        }
    });
    use_escape_layer(open, move || {
        ctx.close_and_restore_focus();
    });

    let rid = root_id.read().clone();
    let is_open = open();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", rid, None, false)], props.attributes]);
    rsx! {
        div {
            "data-slot": "context-menu",
            "data-state": if is_open { "open" } else { "closed" },
            "data-disabled": aria_bool((props.disabled)()),
            ..merged,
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
    /// Region responding to right-click / context-menu events.
    pub children: Element,
}

/// Target surface opening [`Popup`] on `contextmenu` or 500ms touch long-press.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<ContextMenuCtx>();
    use_sync_explicit_id(ctx.trigger_id, &props.attributes);
    let mut long_press_timer = use_hook(|| CopyValue::new(None::<TimeoutGuard>));
    let is_open = (ctx.open)();
    let tid = ctx.trigger_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", tid, None, false)], props.attributes]);
    rsx! {
        div {
            "data-slot": "context-menu-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onmounted: move |evt| ctx.trigger_mounted.set(Some(evt.data())),
            oncontextmenu: move |evt: MouseEvent| {
                if (ctx.disabled)() {
                    return;
                }
                evt.prevent_default();
                let coords = evt.client_coordinates();
                ctx.position.set((coords.x, coords.y));
                ctx.pending_focus_first.set(true);
                ctx.set_open.call(true);
            },
            ontouchstart: move |evt: TouchEvent| {
                if (ctx.disabled)() {
                    return;
                }
                if let Ok(mut slot) = long_press_timer.try_write() {
                    *slot = None;
                }
                let coords = evt.data().touches().first().map(|t| {
                    let c = t.client_coordinates();
                    (c.x, c.y)
                });
                if let Some(guard) = dom::schedule_timeout(500, move || {
                    if let Some((x, y)) = coords {
                        ctx.position.set((x, y));
                    }
                    ctx.pending_focus_first.set(true);
                    ctx.set_open.call(true);
                }) && let Ok(mut slot) = long_press_timer.try_write()
                {
                    *slot = Some(guard);
                }
            },
            ontouchend: move |_| {
                if let Ok(mut slot) = long_press_timer.try_write() {
                    *slot = None;
                }
            },
            ontouchcancel: move |_| {
                if let Ok(mut slot) = long_press_timer.try_write() {
                    *slot = None;
                }
            },
            ontouchmove: move |_| {
                if let Ok(mut slot) = long_press_timer.try_write() {
                    *slot = None;
                }
            },
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] elements.
    pub children: Element,
}

/// Floating context menu panel positioned at the viewport-clamped pointer location.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let mut ctx = use_context::<ContextMenuCtx>();
    use_sync_explicit_id(ctx.popup_id, &props.attributes);
    let anim = use_animated_open(ctx.open);
    use_outside_scroll_lock(ctx.popup_id, ctx.open);
    use_effect(move || {
        let is_open = (ctx.open)();
        if !is_open {
            if *ctx.pending_focus_first.peek() {
                ctx.pending_focus_first.set(false);
            }
            return;
        }
        if *ctx.pending_focus_first.read() && ctx.roving.has_enabled_item() {
            ctx.pending_focus_first.set(false);
            ctx.roving.focus_first();
        }
    });
    let floating = use_floating_point(ctx.open, ctx.position, ctx.popup_id, 8.0);
    if !anim.render() {
        return rsx! {};
    }
    let is_open = (ctx.open)();
    let (x, y) = *ctx.position.read();
    let style = floating.read().as_ref().map_or_else(
        || format!("position:fixed;left:{x:.1}px;top:{y:.1}px;"),
        |pos| pos.style.clone(),
    );
    let pid = ctx.popup_id.read().clone();
    let merged = merge_attributes(vec![
        vec![Attribute::new("id", pid, None, false), Attribute::new("style", style, None, false)],
        props.attributes,
    ]);
    rsx! {
        div {
            role: "menu",
            aria_orientation: "vertical",
            "data-slot": "context-menu-popup",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            onmounted: move |evt| anim.onmounted(evt.data()),
            onkeydown: move |evt: KeyboardEvent| {
                #[cfg(not(target_arch = "wasm32"))]
                if matches!(evt.key(), Key::Named(NamedKey::Escape)) {
                    evt.prevent_default();
                    evt.stop_propagation();
                    ctx.close_and_restore_focus();
                }
                #[cfg(target_arch = "wasm32")]
                let _ = (evt, ctx);
            },
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Zero-based index inside the popup.
    pub index: usize,
    /// Disables this item.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Activation callback.
    #[props(default)]
    pub on_select: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label.
    pub children: Element,
}

/// Activatable context menu entry (`role="menuitem"`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx = use_context::<ContextMenuCtx>();
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let item_id = ctx.roving.item_id(props.index);
    ctx.roving.register(props.index, item_id.clone(), is_disabled);
    let tab_index = if ctx.roving.is_tab_stop(props.index) { 0 } else { -1 };

    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "menuitem",
            disabled: is_disabled,
            aria_disabled: is_disabled.then_some("true"),
            tabindex: "{tab_index}",
            "data-slot": "context-menu-item",
            "data-disabled": aria_bool(is_disabled),
            onmounted: move |evt| ctx.roving.register_mounted(props.index, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(props.index),
            onclick: move |_| {
                if !((ctx.disabled)() || (props.disabled)()) {
                    props.on_select.call(());
                    ctx.set_open.call(false);
                }
            },
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::ArrowDown) => {
                    evt.prevent_default();
                    ctx.roving.focus_move(props.index, 1, *ctx.roving_loop.peek());
                }
                Key::Named(NamedKey::ArrowUp) => {
                    evt.prevent_default();
                    ctx.roving.focus_move(props.index, -1, *ctx.roving_loop.peek());
                }
                Key::Named(NamedKey::Home) => {
                    evt.prevent_default();
                    ctx.roving.focus_first();
                }
                Key::Named(NamedKey::End) => {
                    evt.prevent_default();
                    ctx.roving.focus_last();
                }
                Key::Named(NamedKey::Tab) => ctx.set_open.call(false),
                _ => {}
            },
            ..props.attributes,
            {props.children}
        }
    }
}
