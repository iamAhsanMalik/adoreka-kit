//! `Accordion::Header` semantic heading wrapper with configurable [`HeadingLevel`].

use dioxus::prelude::*;

use crate::core::events::push_flag_attr;
use crate::core::merge_attributes;
use crate::core::render::HeadingLevel;

use super::context::{AccordionContext, AccordionItemContext};
use super::data_attrs;

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Semantic heading tag (`H1`..`H6`, default `H3` matching Base UI).
    #[props(default)]
    pub level: HeadingLevel,
    /// Additional HTML attributes merged onto the heading element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Trigger`].
    pub children: Element,
}

/// Semantic heading wrapping [`super::Trigger`] and labeling [`super::Panel`].
#[component]
pub fn Header(props: HeaderProps) -> Element {
    let root = use_context::<AccordionContext>();
    let item = use_context::<AccordionItemContext>();

    let mut base = vec![
        Attribute::new("data-slot", "accordion-header", None, false),
        Attribute::new(data_attrs::INDEX, item.index.to_string(), None, false),
    ];
    push_flag_attr(&mut base, data_attrs::OPEN, item.is_open(&root));
    push_flag_attr(&mut base, data_attrs::DISABLED, item.is_disabled(&root));
    let merged = merge_attributes(vec![base, props.attributes]);

    match props.level {
        HeadingLevel::H1 => rsx! { h1 { ..merged, {props.children} } },
        HeadingLevel::H2 => rsx! { h2 { ..merged, {props.children} } },
        HeadingLevel::H3 => rsx! { h3 { ..merged, {props.children} } },
        HeadingLevel::H4 => rsx! { h4 { ..merged, {props.children} } },
        HeadingLevel::H5 => rsx! { h5 { ..merged, {props.children} } },
        HeadingLevel::H6 => rsx! { h6 { ..merged, {props.children} } },
    }
}
