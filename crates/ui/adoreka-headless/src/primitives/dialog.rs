//! Accessible modal dialog primitives with focus trap, Escape stack, and scroll lock.

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    aria_bool, data_flag, dom, merge_attributes, use_controlled, use_escape_layer, use_focus_trap,
    use_outside_dismiss_when, use_outside_scroll_lock, use_unique_id,
};

#[derive(Clone, Copy)]
struct DialogCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    is_modal: Signal<bool>,
    trigger_id: Signal<String>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    popup_id: Signal<String>,
    title_id: Signal<String>,
    desc_id: Signal<String>,
    has_title: Signal<bool>,
    has_desc: Signal<bool>,
}

impl DialogCtx {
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
    /// Marks the dialog modal (`aria-modal="true"`, focus trap, outside scroll lock).
    #[props(default = true)]
    pub is_modal: bool,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Child [`Trigger`], [`Backdrop`], and [`Popup`] elements.
    pub children: Element,
}

/// Top-level dialog state coordinator.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let trigger_id = use_unique_id();
    let trigger_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let popup_id = use_unique_id();
    let title_id = use_unique_id();
    let desc_id = use_unique_id();
    let has_title = use_signal(|| false);
    let has_desc = use_signal(|| false);
    let is_modal_prop = props.is_modal;
    let mut is_modal = use_signal(|| is_modal_prop);
    use_effect(use_reactive!(|(is_modal_prop,)| {
        if *is_modal.peek() != is_modal_prop {
            is_modal.set(is_modal_prop);
        }
    }));

    use_context_provider(|| DialogCtx {
        open,
        set_open,
        is_modal,
        trigger_id,
        trigger_mounted,
        popup_id,
        title_id,
        desc_id,
        has_title,
        has_desc,
    });

    rsx! { {props.children} }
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

/// Button opening the parent dialog.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<DialogCtx>();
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
            "data-slot": "dialog-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onmounted: move |evt| ctx.trigger_mounted.set(Some(evt.data())),
            onclick: move |_| ctx.set_open.call(true),
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Backdrop`].
#[derive(Props, Clone, PartialEq)]
pub struct BackdropProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Overlay backdrop rendered while the dialog is open (`aria-hidden="true"`).
#[component]
pub fn Backdrop(props: BackdropProps) -> Element {
    let ctx = use_context::<DialogCtx>();
    if !(ctx.open)() {
        return rsx! {};
    }
    rsx! {
        div {
            aria_hidden: "true",
            "data-slot": "dialog-backdrop",
            "data-state": "open",
            "data-open": data_flag(true),
            ..props.attributes,
        }
    }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Dialog heading, description, body, and close controls.
    pub children: Element,
}

/// Modal surface (`role="dialog"`) with focus trap, Escape stack, and outside dismissal.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<DialogCtx>();
    use_sync_explicit_id(ctx.popup_id, &props.attributes);
    let is_open = (ctx.open)();
    let modal_open = use_memo(move || *ctx.is_modal.read() && (ctx.open)());

    use_focus_trap(ctx.popup_id, modal_open);
    use_outside_scroll_lock(ctx.popup_id, modal_open);
    use_escape_layer(ctx.open, move || {
        ctx.close_and_restore_focus();
    });
    use_outside_dismiss_when(ctx.popup_id, ctx.open, move || {
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
    });

    if !is_open {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    let tid = ctx.title_id.read().clone();
    let did = ctx.desc_id.read().clone();
    let labelledby = (*ctx.has_title.read()).then_some(tid);
    let describedby = (*ctx.has_desc.read()).then_some(did);
    let is_modal = *ctx.is_modal.read();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", pid, None, false)], props.attributes]);

    rsx! {
        div {
            role: "dialog",
            aria_modal: aria_bool(is_modal),
            aria_labelledby: labelledby,
            aria_describedby: describedby,
            tabindex: "-1",
            "data-slot": "dialog-popup",
            "data-state": "open",
            "data-open": data_flag(true),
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

/// Accessible dialog heading wired via `aria-labelledby`.
#[component]
pub fn Title(props: TitleProps) -> Element {
    let mut ctx = use_context::<DialogCtx>();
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
        h2 {
            "data-slot": "dialog-title",
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting description copy.
    pub children: Element,
}

/// Accessible dialog description wired via `aria-describedby`.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let mut ctx = use_context::<DialogCtx>();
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
        p {
            "data-slot": "dialog-description",
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Close`].
#[derive(Props, Clone, PartialEq)]
pub struct CloseProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button label.
    pub children: Element,
}

/// Button closing the parent dialog.
#[component]
pub fn Close(props: CloseProps) -> Element {
    let ctx = use_context::<DialogCtx>();
    rsx! {
        button {
            r#type: "button",
            "data-slot": "dialog-close",
            onclick: move |_| ctx.close_and_restore_focus(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching Radix/shadcn naming (`Dialog::Content`).
pub use Popup as Content;
