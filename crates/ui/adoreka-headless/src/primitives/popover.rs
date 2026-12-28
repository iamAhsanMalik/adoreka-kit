//! Accessible popover primitives with placement attributes, Escape, and outside dismissal.

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    ContentAlign, ContentSide, FloatingOptions, aria_bool, data_flag, dom, merge_attributes,
    use_controlled, use_escape_layer, use_floating, use_focus_trap, use_outside_dismiss_when,
    use_outside_scroll_lock, use_unique_id,
};

#[derive(Clone, Copy)]
struct PopoverCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    is_modal: ReadSignal<bool>,
    root_id: Signal<String>,
    trigger_id: Signal<String>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    popup_id: Signal<String>,
    title_id: Signal<String>,
    desc_id: Signal<String>,
    has_title: Signal<bool>,
    has_desc: Signal<bool>,
}

impl PopoverCtx {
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
    /// Marks the popover modal (`aria-modal="true"`, focus trap, outside scroll lock).
    #[props(default)]
    pub is_modal: ReadSignal<bool>,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Top-level popover container coordinating trigger and floating content.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let root_id = use_unique_id();
    let trigger_id = use_unique_id();
    let trigger_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let popup_id = use_unique_id();
    let title_id = use_unique_id();
    let desc_id = use_unique_id();
    let has_title = use_signal(|| false);
    let has_desc = use_signal(|| false);

    use_context_provider(|| PopoverCtx {
        open,
        set_open,
        is_modal: props.is_modal,
        root_id,
        trigger_id,
        trigger_mounted,
        popup_id,
        title_id,
        desc_id,
        has_title,
        has_desc,
    });

    let rid = root_id.read().clone();
    let is_open = open();
    rsx! {
        div {
            id: "{rid}",
            "data-slot": "popover",
            "data-state": if is_open { "open" } else { "closed" },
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

/// Button toggling the popover surface.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<PopoverCtx>();
    use_sync_explicit_id(ctx.trigger_id, &props.attributes);
    let is_open = (ctx.open)();
    let tid = ctx.trigger_id.read().clone();
    let pid = ctx.popup_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", tid, None, false)], props.attributes]);

    rsx! {
        button {
            r#type: "button",
            aria_haspopup: "dialog",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            "data-slot": "popover-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onmounted: move |evt| ctx.trigger_mounted.set(Some(evt.data())),
            onclick: move |evt| {
                evt.stop_propagation();
                ctx.set_open.call(!(ctx.open)());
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
    /// Popover contents.
    pub children: Element,
}

/// Floating popover dialog surface with Escape and outside-click dismissal.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<PopoverCtx>();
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
    let modal_open = use_memo(move || (ctx.is_modal)() && (ctx.open)());
    use_focus_trap(ctx.popup_id, modal_open);
    use_outside_scroll_lock(ctx.popup_id, modal_open);
    use_escape_layer(ctx.open, move || {
        ctx.close_and_restore_focus();
    });
    use_outside_dismiss_when(ctx.root_id, ctx.open, move || {
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
    });

    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    let tid = ctx.title_id.read().clone();
    let did = ctx.desc_id.read().clone();
    let labelledby = (*ctx.has_title.read()).then_some(tid);
    let describedby = (*ctx.has_desc.read()).then_some(did);
    let is_modal = (ctx.is_modal)();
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
            role: "dialog",
            aria_modal: aria_bool(is_modal),
            aria_labelledby: labelledby,
            aria_describedby: describedby,
            "data-slot": "popover-popup",
            "data-state": "open",
            "data-open": data_flag(true),
            "data-side": side_attr,
            "data-align": align_attr,
            onkeydown: move |evt: KeyboardEvent| {
                if matches!(evt.key(), Key::Named(NamedKey::Escape)) {
                    evt.prevent_default();
                    evt.stop_propagation();
                    ctx.close_and_restore_focus();
                }
            },
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Heading text.
    pub children: Element,
}

/// Accessible popover heading linked via `aria-labelledby`.
#[component]
pub fn Title(props: TitleProps) -> Element {
    let mut ctx = use_context::<PopoverCtx>();
    use_sync_explicit_id(ctx.title_id, &props.attributes);
    use_effect(move || {
        if !*ctx.has_title.peek() {
            ctx.has_title.set(true);
        }
    });
    use_drop(move || {
        if ctx.has_title.try_peek().is_ok_and(|v| *v)
            && let Ok(mut has) = ctx.has_title.try_write()
        {
            *has = false;
        }
    });
    let tid = ctx.title_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", tid, None, false)], props.attributes]);
    rsx! {
        div { "data-slot": "popover-title", ..merged, {props.children} }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting copy.
    pub children: Element,
}

/// Accessible popover description linked via `aria-describedby`.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let mut ctx = use_context::<PopoverCtx>();
    use_sync_explicit_id(ctx.desc_id, &props.attributes);
    use_effect(move || {
        if !*ctx.has_desc.peek() {
            ctx.has_desc.set(true);
        }
    });
    use_drop(move || {
        if ctx.has_desc.try_peek().is_ok_and(|v| *v)
            && let Ok(mut has) = ctx.has_desc.try_write()
        {
            *has = false;
        }
    });
    let did = ctx.desc_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", did, None, false)], props.attributes]);
    rsx! {
        p { "data-slot": "popover-description", ..merged, {props.children} }
    }
}

/// Props for [`Close`].
#[derive(Props, Clone, PartialEq)]
pub struct CloseProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Close button label.
    pub children: Element,
}

/// Button closing the parent popover.
#[component]
pub fn Close(props: CloseProps) -> Element {
    let ctx = use_context::<PopoverCtx>();
    rsx! {
        button {
            r#type: "button",
            "data-slot": "popover-close",
            onclick: move |_| ctx.close_and_restore_focus(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching Radix/shadcn naming (`Popover::Content`).
pub use Popup as Content;
