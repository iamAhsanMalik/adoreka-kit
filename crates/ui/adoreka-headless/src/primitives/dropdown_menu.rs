//! Accessible dropdown menu primitives (`role="menu"`, `role="menuitem"`, roving focus,
//! and viewport-aware floating positioning).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::{AttributeValue, use_drop};

fn use_sync_explicit_id(mut id_sig: Signal<String>, attrs: &[Attribute]) {
    let custom_id = attrs.iter().rev().find_map(|a| {
        if a.name == "id"
            && a.namespace.is_none()
            && let AttributeValue::Text(s) = &a.value
            && !s.is_empty()
        {
            Some(s.clone())
        } else {
            None
        }
    });
    let orig_id = use_hook(|| id_sig.peek().clone());
    let orig_drop = orig_id.clone();
    use_effect(use_reactive!(|(custom_id,)| {
        let target = custom_id.as_deref().unwrap_or(orig_id.as_str());
        if id_sig.peek().as_str() != target {
            id_sig.set(target.to_owned());
        }
    }));
    use_drop(move || {
        if id_sig.try_peek().is_ok_and(|cur| cur.as_str() != orig_drop.as_str())
            && let Ok(mut id) = id_sig.try_write()
        {
            id.clone_from(&orig_drop);
        }
    });
}

use crate::core::{
    ContentAlign, ContentSide, FloatingOptions, RovingState, aria_bool, data_flag,
    merge_attributes, use_controlled, use_escape_layer, use_floating, use_outside_dismiss_when,
    use_roving_state, use_unique_id,
};

#[derive(Clone, Copy)]
struct DropdownMenuCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,
    root_id: Signal<String>,
    trigger_id: Signal<String>,
    popup_id: Signal<String>,
    roving: RovingState,
    pending_focus_first: Signal<bool>,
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
    let trigger_id = use_unique_id();
    let popup_id = use_unique_id();
    let roving = use_roving_state(0);
    let pending_focus_first = use_signal(|| false);

    use_context_provider(|| DropdownMenuCtx {
        open,
        set_open,
        disabled: props.disabled,
        root_id,
        trigger_id,
        popup_id,
        roving,
        pending_focus_first,
    });

    let rid = root_id.read().clone();
    let is_open = open();
    rsx! {
        div {
            id: "{rid}",
            "data-slot": "dropdown-menu",
            "data-state": if is_open { "open" } else { "closed" },
            "data-disabled": aria_bool((props.disabled)()),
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
    /// Trigger label.
    pub children: Element,
}

/// Button toggling the dropdown menu (`aria-haspopup="menu"`, `aria-expanded`).
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<DropdownMenuCtx>();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)();
    let tid = ctx.trigger_id.read().clone();
    let pid = ctx.popup_id.read().clone();

    rsx! {
        button {
            id: "{tid}",
            r#type: "button",
            aria_haspopup: "menu",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            disabled: is_disabled,
            "data-slot": "dropdown-menu-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onclick: move |_| {
                if !(ctx.disabled)() {
                    let next = !(ctx.open)();
                    ctx.set_open.call(next);
                    if next {
                        ctx.roving.set_focused(0);
                    }
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if matches!(evt.key(), Key::Named(NamedKey::ArrowDown)) && !(ctx.disabled)() {
                    evt.prevent_default();
                    ctx.pending_focus_first.set(true);
                    ctx.set_open.call(true);
                }
            },
            ..props.attributes,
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
    use_effect(move || {
        let is_open = (ctx.open)();
        if !is_open {
            if *ctx.pending_focus_first.peek() {
                ctx.pending_focus_first.set(false);
            }
            return;
        }
        let pending = *ctx.pending_focus_first.read();
        if pending && ctx.roving.has_enabled_item() {
            ctx.pending_focus_first.set(false);
            ctx.roving.focus_first();
        }
    });
    use_outside_dismiss_when(ctx.root_id, ctx.open, move || {
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
    });
    use_escape_layer(ctx.open, move || {
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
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
            role: "menu",
            "data-slot": "dropdown-menu-popup",
            "data-state": "open",
            "data-open": data_flag(true),
            "data-side": side_attr,
            "data-align": align_attr,
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps<T: Clone + PartialEq + 'static> {
    /// Zero-based index for roving keyboard navigation.
    pub index: usize,
    /// Value emitted via `on_select` when activated.
    pub value: T,
    /// Disables this menu item.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked with `value` when activated.
    #[props(default)]
    pub on_select: Callback<T>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label content.
    pub children: Element,
}

/// Activatable menu item exposing `role="menuitem"` and arrow-key roving focus.
#[component]
pub fn Item<T: Clone + PartialEq + 'static>(props: ItemProps<T>) -> Element {
    let ctx = use_context::<DropdownMenuCtx>();
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let item_id = ctx.roving.item_id(props.index);
    ctx.roving.register(props.index, item_id.clone(), is_disabled);
    let tab_index = if ctx.roving.is_tab_stop(props.index) { 0 } else { -1 };
    let val = props.value.clone();

    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "menuitem",
            disabled: is_disabled,
            aria_disabled: is_disabled.then_some("true"),
            tabindex: "{tab_index}",
            "data-slot": "dropdown-menu-item",
            "data-disabled": aria_bool(is_disabled),
            onmounted: move |evt| ctx.roving.register_mounted(props.index, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(props.index),
            onclick: move |_| {
                if !((ctx.disabled)() || (props.disabled)()) {
                    props.on_select.call(val.clone());
                    ctx.set_open.call(false);
                }
            },
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::ArrowDown) => {
                    evt.prevent_default();
                    ctx.roving.focus_move(props.index, 1, true);
                }
                Key::Named(NamedKey::ArrowUp) => {
                    evt.prevent_default();
                    ctx.roving.focus_move(props.index, -1, true);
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

/// Alias matching Radix/shadcn naming (`DropdownMenu::Content`).
pub use Popup as Content;
