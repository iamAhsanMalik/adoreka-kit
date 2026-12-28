//! Accessible dropdown menu primitives (`role="menu"`, `role="menuitem"`, roving focus,
//! and viewport-aware floating positioning).

mod item;

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    ContentAlign, ContentSide, FloatingOptions, RovingState, aria_bool, data_flag, dom,
    merge_attributes, use_animated_open, use_controlled, use_escape_layer, use_floating,
    use_outside_dismiss_when, use_roving_state, use_unique_id,
};

pub use item::{Item, ItemProps};

#[derive(Clone, Copy)]
pub(super) struct DropdownMenuCtx {
    pub(super) open: Memo<bool>,
    pub(super) set_open: Callback<bool>,
    pub(super) disabled: ReadSignal<bool>,
    pub(super) roving_loop: Signal<bool>,
    pub(super) root_id: Signal<String>,
    pub(super) trigger_id: Signal<String>,
    pub(super) trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    pub(super) popup_id: Signal<String>,
    pub(super) roving: RovingState,
    pub(super) pending_focus_first: Signal<bool>,
    pub(super) pending_focus_last: Signal<bool>,
}

impl DropdownMenuCtx {
    pub(super) fn close_and_restore_focus(self) {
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
    /// Disables the menu trigger and items.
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

/// Top-level dropdown menu container managing open state and dismiss handlers.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let root_id = use_unique_id();
    use_sync_explicit_id(root_id, &props.attributes);
    let trigger_id = use_unique_id();
    let trigger_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let popup_id = use_unique_id();
    let roving = use_roving_state(0);
    let pending_focus_first = use_signal(|| false);
    let pending_focus_last = use_signal(|| false);

    let roving_loop_prop = props.roving_loop;
    let mut roving_loop = use_signal(|| roving_loop_prop);
    use_effect(use_reactive!(|(roving_loop_prop,)| {
        if *roving_loop.peek() != roving_loop_prop {
            roving_loop.set(roving_loop_prop);
        }
    }));

    use_context_provider(|| DropdownMenuCtx {
        open,
        set_open,
        disabled: props.disabled,
        roving_loop,
        root_id,
        trigger_id,
        trigger_mounted,
        popup_id,
        roving,
        pending_focus_first,
        pending_focus_last,
    });

    let rid = root_id.read().clone();
    let is_open = open();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", rid, None, false)], props.attributes]);
    rsx! {
        div {
            "data-slot": "dropdown-menu",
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
    /// Trigger label.
    pub children: Element,
}

/// Button toggling the dropdown menu (`aria-haspopup="menu"`, `aria-expanded`).
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<DropdownMenuCtx>();
    use_sync_explicit_id(ctx.trigger_id, &props.attributes);
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)();
    let tid = ctx.trigger_id.read().clone();
    let pid = ctx.popup_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", tid, None, false)], props.attributes]);

    rsx! {
        button {
            r#type: "button",
            aria_haspopup: "menu",
            aria_expanded: aria_bool(is_open),
            aria_controls: is_open.then_some(pid),
            disabled: is_disabled,
            "data-slot": "dropdown-menu-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onmounted: move |evt| ctx.trigger_mounted.set(Some(evt.data())),
            onclick: move |_| {
                if !(ctx.disabled)() {
                    let next = !(ctx.open)();
                    ctx.set_open.call(next);
                    if next {
                        ctx.roving.set_focused(0);
                    }
                }
            },
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::ArrowDown) if !(ctx.disabled)() => {
                    evt.prevent_default();
                    ctx.pending_focus_last.set(false);
                    ctx.pending_focus_first.set(true);
                    ctx.set_open.call(true);
                }
                Key::Named(NamedKey::ArrowUp) if !(ctx.disabled)() => {
                    evt.prevent_default();
                    ctx.pending_focus_first.set(false);
                    ctx.pending_focus_last.set(true);
                    ctx.set_open.call(true);
                }
                Key::Named(NamedKey::Tab) if (ctx.open)() => ctx.set_open.call(false),
                _ => {}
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
    /// Offset gap between trigger and popup in pixels.
    #[props(default = 6.0)]
    pub side_offset: f64,
    /// Automatically flip/shift within the viewport using `use_floating` on `wasm32`.
    #[props(default = true)]
    pub auto_position: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] elements.
    pub children: Element,
}

/// Menu popup container exposing `role="menu"`.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let mut ctx = use_context::<DropdownMenuCtx>();
    use_sync_explicit_id(ctx.popup_id, &props.attributes);
    let anim = use_animated_open(ctx.open);
    let auto_pos_prop = props.auto_position;
    let mut auto_pos = use_signal(|| auto_pos_prop);
    use_effect(use_reactive!(|(auto_pos_prop,)| {
        if *auto_pos.peek() != auto_pos_prop {
            auto_pos.set(auto_pos_prop);
        }
    }));
    let float_open = use_memo(move || *auto_pos.read() && anim.render());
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
    use_effect(move || {
        let is_open = (ctx.open)();
        if !is_open {
            if *ctx.pending_focus_first.peek() {
                ctx.pending_focus_first.set(false);
            }
            if *ctx.pending_focus_last.peek() {
                ctx.pending_focus_last.set(false);
            }
            return;
        }
        let want_first = *ctx.pending_focus_first.read();
        let want_last = *ctx.pending_focus_last.read();
        if (want_first || want_last) && ctx.roving.has_enabled_item() {
            if want_first {
                ctx.pending_focus_first.set(false);
                ctx.roving.focus_first();
            } else {
                ctx.pending_focus_last.set(false);
                ctx.roving.focus_last();
            }
        }
    });
    use_outside_dismiss_when(ctx.root_id, ctx.open, move || {
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
    });
    use_escape_layer(ctx.open, move || {
        ctx.close_and_restore_focus();
    });
    if !anim.render() {
        return rsx! {};
    }
    let is_open = (ctx.open)();
    let tid = ctx.trigger_id.read().clone();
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
            role: "menu",
            aria_labelledby: "{tid}",
            "data-slot": "dropdown-menu-popup",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-side": side_attr,
            "data-align": align_attr,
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

/// Alias matching Radix/shadcn naming (`DropdownMenu::Content`).
pub use Popup as Content;
