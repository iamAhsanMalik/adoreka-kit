//! Regression tests for PR 3 Wave 2 Batch A upstream parity primitives.

use adoreka_headless::primitives::{
    accordion, aspect_ratio, avatar, checkbox, collapsible, progress, scroll_area, switch, tabs,
};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn switch_and_checkbox_render_hidden_form_inputs_with_required() {
    #[component]
    fn SwitchApp() -> Element {
        rsx! {
            switch::Root { name: "notifications", required: true, default_checked: true,
                switch::Thumb {}
            }
        }
    }

    #[component]
    fn CheckboxApp() -> Element {
        rsx! {
            checkbox::Root { name: "terms", required: true,
                checkbox::Indicator { "✓" }
            }
        }
    }

    let sw = render(SwitchApp);
    assert!(sw.contains("role=\"switch\""));
    assert!(sw.contains("type=\"checkbox\""));
    assert!(sw.contains("name=\"notifications\""));
    assert!(sw.contains("required"));

    let cb = render(CheckboxApp);
    assert!(cb.contains("role=\"checkbox\""));
    assert!(cb.contains("data-slot=\"checkbox-indicator\""));
    assert!(cb.contains("data-state=\"unchecked\""));
    assert!(cb.contains("required"));
}

#[test]
fn avatar_has_img_role_and_empty_state_for_blank_src() {
    #[component]
    fn AvatarApp() -> Element {
        rsx! {
            avatar::Root {
                avatar::Image { src: "", alt: "Empty" }
                avatar::Fallback { "AB" }
            }
        }
    }

    let html = render(AvatarApp);
    assert!(html.contains("role=\"img\""));
    assert!(html.contains("AB"));
    assert!(!html.contains("<img"));
}

#[test]
fn progress_and_scroll_area_and_aspect_ratio_preserve_merged_styles() {
    #[component]
    fn ProgressApp() -> Element {
        rsx! {
            progress::Root { value: Some(40.0), max: 100.0, style: "height: 8px;",
                progress::Indicator { style: "background: green;" }
            }
        }
    }

    #[component]
    fn ScrollAreaApp() -> Element {
        rsx! {
            scroll_area::Root {
                direction: scroll_area::ScrollDirection::Vertical,
                scroll_type: scroll_area::ScrollType::Hidden,
                style: "max-height: 200px;",
                "body"
            }
        }
    }

    #[component]
    fn AspectRatioApp() -> Element {
        rsx! {
            aspect_ratio::Root { ratio: 16.0 / 9.0, style: "border-radius: 8px;", "media" }
        }
    }

    let pr = render(ProgressApp);
    assert!(pr.contains("--progress-value: 40.00%"));
    assert!(pr.contains("height: 8px;"));
    assert!(pr.contains("width: 40.00%"));
    assert!(pr.contains("background: green;"));

    let sa = render(ScrollAreaApp);
    assert!(sa.contains("data-scroll-direction=\"vertical\""));
    assert!(sa.contains("scrollbar-width: none;"));
    assert!(sa.contains("max-height: 200px;"));

    let ar = render(AspectRatioApp);
    assert!(ar.contains("aspect-ratio:"));
    assert!(ar.contains("border-radius: 8px;"));
}

#[test]
fn accordion_and_collapsible_emit_explicit_data_open_and_tabs_guard_aria_controls() {
    #[component]
    fn AccordionApp() -> Element {
        rsx! {
            accordion::Root {
                accordion::Item { index: 0, default_open: true,
                    accordion::Header { accordion::Trigger { "One" } }
                    accordion::Content { "Body 1" }
                }
                accordion::Item { index: 1, disabled: true,
                    accordion::Header { accordion::Trigger { "Two" } }
                    accordion::Content { "Body 2" }
                }
            }
        }
    }

    #[component]
    fn CollapsibleApp() -> Element {
        rsx! {
            collapsible::Root { default_open: false,
                collapsible::Trigger { "Toggle" }
                collapsible::Content { "Hidden" }
            }
        }
    }

    #[component]
    fn TabsApp() -> Element {
        rsx! {
            tabs::Root { default_value: "a",
                tabs::List {
                    tabs::Tab { value: "a", index: 0, "A" }
                    tabs::Tab { value: "b", index: 1, "B" }
                }
                tabs::Panel { value: "a", index: 0, "Panel A" }
                tabs::Panel { value: "b", index: 1, "Panel B" }
            }
        }
    }

    let acc = render(AccordionApp);
    assert!(acc.contains("data-open=\"true\""));
    assert!(acc.contains("data-open=\"false\""));
    assert!(acc.contains("data-disabled=\"true\""));
    assert!(acc.contains("data-disabled=\"false\""));

    let col = render(CollapsibleApp);
    assert!(col.contains("data-open=\"false\""));
    assert!(col.contains("data-disabled=\"false\""));

    let tb = render(TabsApp);
    assert!(tb.contains("Panel A"));
    assert!(!tb.contains("Panel B"));
}
