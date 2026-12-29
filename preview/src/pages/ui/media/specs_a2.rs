//! Static API specs for Media & Workspace (part 1b: Bubble, Carousel).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const BUBBLE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Bubble",
    description: "Chat message bubble supporting Start/End placement, 3 visual variants (Default, Filled, Outline), avatar, header, footer, and typing indicator.",
    badge: Some("3 vars"),
    styled_code: r#"use adoreka_kit::ui::bubble::{self, BubblePlacement, BubbleVariant};
use dioxus::prelude::*;

#[component]
pub fn ChatBubbles() -> Element {
    rsx! {
        bubble::Root { placement: BubblePlacement::Start, variant: BubbleVariant::Outline,
            bubble::Avatar { "AI" }
            bubble::Content { "How can I help with your layout?" }
        }
        bubble::Root { placement: BubblePlacement::End, variant: BubbleVariant::Filled,
            bubble::Content { "Show me headless Dioxus patterns." }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::bubble::{self, BubblePlacement, BubbleVariant};
use dioxus::prelude::*;

#[component]
pub fn HeadlessBubble() -> Element {
    rsx! { bubble::Root { placement: BubblePlacement::End, variant: BubbleVariant::Filled, bubble::Content { "Hello" } } }
}"#,
    anatomy: "Root { placement, variant, Avatar {} Header {} Content {} Footer {} Typing {} }",
    parts: &[
        PartRow { name: "bubble::Root", role: "div", desc: "Alignment and variant wrapper." },
        PartRow { name: "Typing", role: "status", desc: "Live typing indicator label." },
    ],
    props: &[
        PropRow {
            name: "placement",
            ty: "BubblePlacement",
            default: "Start",
            desc: "Inline start or end alignment.",
        },
        PropRow {
            name: "variant",
            ty: "BubbleVariant",
            default: "Default",
            desc: "Visual emphasis surface.",
        },
    ],
    variants_info: &[
        PropRow { name: "BubblePlacement", ty: "enum", default: "Start", desc: "Start | End" },
        PropRow {
            name: "BubbleVariant",
            ty: "enum",
            default: "Default",
            desc: "Default | Filled | Outline",
        },
    ],
    data_attrs: &[
        DataAttrRow {
            attr: "data-placement",
            values: "start | end",
            target: "bubble",
            desc: "Horizontal alignment.",
        },
        DataAttrRow {
            attr: "data-variant",
            values: "default | filled | outline",
            target: "bubble",
            desc: "Surface emphasis.",
        },
    ],
    keys: &[],
    a11y_notes: "Typing slot exposes live status text for screen readers.",
};

pub const CAROUSEL_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Carousel",
    description: "Looping slide carousel supporting Horizontal and Vertical orientations, previous/next controls, and clickable slide indicators.",
    badge: Some("2 axes"),
    styled_code: r#"use adoreka_kit::ui::carousel::{self, CarouselOrientation};
use dioxus::prelude::*;

#[component]
pub fn FeatureCarousel() -> Element {
    rsx! {
        carousel::Root { loop_slides: true, orientation: CarouselOrientation::Horizontal,
            carousel::Viewport {
                carousel::Track {
                    carousel::Slide { index: 0, "Slide 1" }
                    carousel::Slide { index: 1, "Slide 2" }
                }
            }
            carousel::Previous { "Prev" }
            carousel::Indicators { carousel::Indicator { index: 0 } carousel::Indicator { index: 1 } }
            carousel::Next { "Next" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::carousel::{self, CarouselOrientation};
use dioxus::prelude::*;

#[component]
pub fn HeadlessCarousel() -> Element {
    rsx! {
        carousel::Root { loop_slides: true, orientation: CarouselOrientation::Horizontal,
            carousel::Viewport { carousel::Track { carousel::Slide { index: 0, "Slide 1" } } }
        }
    }
}"#,
    anatomy: "Root { Viewport { Track { Slide { index } } } Previous {} Indicators { Indicator { index } } Next {} }",
    parts: &[
        PartRow {
            name: "carousel::Root",
            role: "region",
            desc: "Carousel coordinator with aria-label.",
        },
        PartRow {
            name: "Previous / Next / Indicator",
            role: "button",
            desc: "Slide navigation controls.",
        },
    ],
    props: &[
        PropRow {
            name: "loop_slides",
            ty: "bool",
            default: "false",
            desc: "Wraps around at ends.",
        },
        PropRow {
            name: "orientation",
            ty: "CarouselOrientation",
            default: "Horizontal",
            desc: "Scroll/navigation axis.",
        },
    ],
    variants_info: &[PropRow {
        name: "CarouselOrientation",
        ty: "enum",
        default: "Horizontal",
        desc: "Horizontal | Vertical",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-orientation",
        values: "horizontal | vertical",
        target: "carousel",
        desc: "Layout axis.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "Control",
        behavior: "Activates slide controls and indicators.",
    }],
    a11y_notes: "Provides explicit labels on slide indicators and never auto-advances without user consent (WCAG 2.2.2).",
};
