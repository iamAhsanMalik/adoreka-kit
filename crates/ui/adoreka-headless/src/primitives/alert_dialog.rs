//! Accessible alert dialog primitives (`role="alertdialog"`) requiring explicit confirmation.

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
    aria_bool, data_flag, merge_attributes, use_controlled, use_escape_layer, use_focus_trap,
    use_outside_scroll_lock, use_unique_id,
};

#[derive(Clone, Copy)]
struct AlertDialogCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    popup_id: Signal<String>,
    title_id: Signal<String>,
    desc_id: Signal<String>,
    has_title: Signal<bool>,
    has_desc: Signal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled open state.
    pub open: ReadSignal<Option<bool>>,
    /// Default open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Child [`Trigger`], [`Backdrop`], and [`Popup`] elements.
    pub children: Element,
}

/// Top-level alert dialog coordinator.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let popup_id = use_unique_id();
    let title_id = use_unique_id();
    let desc_id = use_unique_id();
    let has_title = use_signal(|| false);
    let has_desc = use_signal(|| false);

    use_context_provider(|| AlertDialogCtx {
        open,
        set_open,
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

/// Button opening the alert dialog.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<AlertDialogCtx>();
    let is_open = (ctx.open)();
    let pid = ctx.popup_id.read().clone();
    rsx! {
        button {
            r#type: "button",
            aria_haspopup: "dialog",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            "data-slot": "alert-dialog-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onclick: move |_| ctx.set_open.call(true),
            ..props.attributes,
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

/// Modal backdrop displayed while open (`aria-hidden="true"`).
#[component]
pub fn Backdrop(props: BackdropProps) -> Element {
    let ctx = use_context::<AlertDialogCtx>();
    if !(ctx.open)() {
        return rsx! {};
    }
    rsx! {
        div {
            aria_hidden: "true",
            "data-slot": "alert-dialog-backdrop",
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
    /// Dialog content including [`Title`], [`Description`], and [`Actions`].
    pub children: Element,
}

/// Alert modal surface (`role="alertdialog"`, `aria-modal="true"`) with focus trap and Escape.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<AlertDialogCtx>();
    use_sync_explicit_id(ctx.popup_id, &props.attributes);
    use_focus_trap(ctx.popup_id, ctx.open);
    use_outside_scroll_lock(ctx.popup_id, ctx.open);
    use_escape_layer(ctx.open, move || {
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
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", pid, None, false)], props.attributes]);

    rsx! {
        div {
            role: "alertdialog",
            aria_modal: "true",
            aria_labelledby: labelledby,
            aria_describedby: describedby,
            tabindex: "-1",
            "data-slot": "alert-dialog-popup",
            "data-state": "open",
            "data-open": data_flag(true),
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
    /// Heading label.
    pub children: Element,
}

/// Accessible heading linked via `aria-labelledby`.
#[component]
pub fn Title(props: TitleProps) -> Element {
    let mut ctx = use_context::<AlertDialogCtx>();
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
        h2 { "data-slot": "alert-dialog-title", ..merged, {props.children} }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Warning/confirmation copy.
    pub children: Element,
}

/// Accessible description linked via `aria-describedby`.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let mut ctx = use_context::<AlertDialogCtx>();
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
        p { "data-slot": "alert-dialog-description", ..merged, {props.children} }
    }
}

/// Props for [`Actions`].
#[derive(Props, Clone, PartialEq)]
pub struct ActionsProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Action buttons ([`Close`], [`Action()`]).
    pub children: Element,
}

/// Container wrapping confirmation and cancellation buttons.
#[component]
pub fn Actions(props: ActionsProps) -> Element {
    rsx! {
        div { "data-slot": "alert-dialog-actions", ..props.attributes, {props.children} }
    }
}

/// Props for [`Action()`].
#[derive(Props, Clone, PartialEq)]
pub struct ActionProps {
    /// Callback fired when confirming the action.
    #[props(default)]
    pub onclick: EventHandler<MouseEvent>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button label.
    pub children: Element,
}

/// Primary confirmation button that invokes `onclick` and closes the dialog.
#[component]
pub fn Action(props: ActionProps) -> Element {
    let ctx = use_context::<AlertDialogCtx>();
    let tab_index = if (ctx.open)() { "0" } else { "-1" };
    rsx! {
        button {
            r#type: "button",
            tabindex: tab_index,
            "data-slot": "alert-dialog-action",
            onclick: move |evt| {
                props.onclick.call(evt);
                ctx.set_open.call(false);
            },
            ..props.attributes,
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
    /// Cancel button label.
    pub children: Element,
}

/// Cancel button closing the alert dialog.
#[component]
pub fn Close(props: CloseProps) -> Element {
    let ctx = use_context::<AlertDialogCtx>();
    let tab_index = if (ctx.open)() { "0" } else { "-1" };
    rsx! {
        button {
            r#type: "button",
            tabindex: tab_index,
            "data-slot": "alert-dialog-close",
            onclick: move |_| ctx.set_open.call(false),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching Radix/shadcn naming (`AlertDialog::Content`).
pub use Popup as Content;
