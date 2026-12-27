//! Scrollable container primitive exposing direction and scrollbar policy attributes.

use dioxus::prelude::*;

use crate::core::{data_flag, merge_attributes};

/// Scroll axis policy emitted as `data-direction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollDirection {
    /// Allow vertical scrolling only.
    Vertical,
    /// Allow horizontal scrolling only.
    Horizontal,
    /// Allow scrolling in both directions.
    #[default]
    Both,
}

impl ScrollDirection {
    /// Returns the `data-direction` token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
            Self::Both => "both",
        }
    }
}

/// Scrollbar visibility policy emitted as `data-scroll-type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollType {
    /// Browser default scrollbar visibility.
    #[default]
    Auto,
    /// Always keep scrollbars visible.
    Always,
    /// Hide scrollbars visually while keeping scrolling enabled.
    Hidden,
}

impl ScrollType {
    /// Returns the `data-scroll-type` token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Always => "always",
            Self::Hidden => "hidden",
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Allowed scroll axis.
    #[props(default)]
    pub direction: ReadSignal<ScrollDirection>,
    /// Marks scrollbars permanently visible when `true`.
    #[props(default)]
    pub always_show_scrollbars: ReadSignal<bool>,
    /// Scrollbar visibility policy.
    #[props(default)]
    pub scroll_type: ReadSignal<ScrollType>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Scrollable content.
    pub children: Element,
}

/// Scrollable region exposing `data-direction`, `data-scroll-type`, and overflow style.
#[component]
pub fn Root(props: RootProps) -> Element {
    let dir = (props.direction)();
    let scroll_type = (props.scroll_type)();
    let always = (props.always_show_scrollbars)();

    let effective_type = if always { ScrollType::Always } else { scroll_type };
    let overflow_style = match (effective_type, dir) {
        (ScrollType::Auto, ScrollDirection::Vertical) => "overflow-x: hidden; overflow-y: auto;",
        (ScrollType::Auto, ScrollDirection::Horizontal) => "overflow-x: auto; overflow-y: hidden;",
        (ScrollType::Auto, ScrollDirection::Both) => "overflow-x: auto; overflow-y: auto;",
        (ScrollType::Always, ScrollDirection::Vertical) => {
            "overflow-x: hidden; overflow-y: scroll;"
        }
        (ScrollType::Always, ScrollDirection::Horizontal) => {
            "overflow-x: scroll; overflow-y: hidden;"
        }
        (ScrollType::Always, ScrollDirection::Both) => "overflow-x: scroll; overflow-y: scroll;",
        (ScrollType::Hidden, ScrollDirection::Vertical) => {
            "overflow-x: hidden; overflow-y: scroll; scrollbar-width: none;"
        }
        (ScrollType::Hidden, ScrollDirection::Horizontal) => {
            "overflow-x: scroll; overflow-y: hidden; scrollbar-width: none;"
        }
        (ScrollType::Hidden, ScrollDirection::Both) => {
            "overflow-x: scroll; overflow-y: scroll; scrollbar-width: none;"
        }
    };
    let merged = merge_attributes(vec![
        vec![Attribute::new("style", overflow_style, None, false)],
        props.attributes,
    ]);

    rsx! {
        div {
            "data-slot": "scroll-area",
            "data-direction": dir.as_str(),
            "data-scroll-direction": dir.as_str(),
            "data-scroll-type": scroll_type.as_str(),
            "data-always-show-scrollbars": data_flag(always),
            ..merged,
            {props.children}
        }
    }
}
