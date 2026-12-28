//! Secondary popover parts: [`Title`], [`Description`], and [`Close`].

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::PopoverCtx;
use crate::core::attributes::use_sync_explicit_id;
use crate::core::merge_attributes;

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
