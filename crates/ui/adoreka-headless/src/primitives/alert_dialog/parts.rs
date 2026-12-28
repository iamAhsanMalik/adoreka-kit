//! Secondary alert dialog parts: [`Title`], [`Description`], [`Actions`], [`Action()`], and [`Close`].

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::AlertDialogCtx;
use crate::core::attributes::use_sync_explicit_id;
use crate::core::merge_attributes;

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
                ctx.close_and_restore_focus();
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
            onclick: move |_| ctx.close_and_restore_focus(),
            ..props.attributes,
            {props.children}
        }
    }
}
