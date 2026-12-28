//! Structural drawer parts: [`Handle`], [`Header`], [`Footer`], [`Title`], [`Description`], and [`Close`].

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::DrawerCtx;
use crate::core::attributes::use_sync_explicit_id;
use crate::core::merge_attributes;

/// Props for [`Handle`].
#[derive(Props, Clone, PartialEq)]
pub struct HandleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Decorative drag-handle bar rendered inside bottom/top drawers.
#[component]
pub fn Handle(props: HandleProps) -> Element {
    rsx! {
        div {
            aria_hidden: "true",
            "data-slot": "drawer-handle",
            ..props.attributes,
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header contents such as [`Title`] and [`Description`].
    pub children: Element,
}

/// Structural header section inside [`super::Popup`].
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! {
        div {
            "data-slot": "drawer-header",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Footer`].
#[derive(Props, Clone, PartialEq)]
pub struct FooterProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Footer actions such as [`Close`] or submit buttons.
    pub children: Element,
}

/// Structural footer section inside [`super::Popup`].
#[component]
pub fn Footer(props: FooterProps) -> Element {
    rsx! {
        div {
            "data-slot": "drawer-footer",
            ..props.attributes,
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

/// Accessible drawer title wired to `aria-labelledby`.
#[component]
pub fn Title(props: TitleProps) -> Element {
    let mut ctx = use_context::<DrawerCtx>();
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
    rsx! { h2 { "data-slot": "drawer-title", ..merged, {props.children} } }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting description text.
    pub children: Element,
}

/// Accessible drawer description wired to `aria-describedby`.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let mut ctx = use_context::<DrawerCtx>();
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
    rsx! { p { "data-slot": "drawer-description", ..merged, {props.children} } }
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

/// Button closing the parent drawer and restoring focus to [`super::Trigger`].
#[component]
pub fn Close(props: CloseProps) -> Element {
    let ctx = use_context::<DrawerCtx>();
    rsx! {
        button {
            r#type: "button",
            "data-slot": "drawer-close",
            onclick: move |_| ctx.close_and_restore_focus(),
            ..props.attributes,
            {props.children}
        }
    }
}
