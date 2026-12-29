//! Static API specs for Navigation & Menus (part 2: remaining 6 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const STEPPER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Stepper",
    description: "Accessible multi-step workflow progress list supporting Horizontal and Vertical orientations with pending/active/completed states.",
    badge: Some("H / V"),
    styled_code: r#"use adoreka_kit::ui::stepper::{self, StepperOrientation};
use dioxus::prelude::*;

#[component]
pub fn OnboardingStepper() -> Element {
    rsx! {
        stepper::Root { active_step: None, default_step: 1, orientation: StepperOrientation::Horizontal,
            stepper::Item { step: 0,
                stepper::Trigger { stepper::Indicator { "1" } stepper::Title { "Account" } stepper::Description { "Verified" } }
            }
            stepper::Separator {}
            stepper::Item { step: 1,
                stepper::Trigger { stepper::Indicator { "2" } stepper::Title { "Workspace" } }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::stepper::{self, StepperOrientation};
use dioxus::prelude::*;

#[component]
pub fn HeadlessStepper() -> Element {
    rsx! {
        stepper::Root { active_step: None, default_step: 0, orientation: StepperOrientation::Horizontal,
            stepper::Item { step: 0, stepper::Trigger { stepper::Indicator { "1" } stepper::Title { "Start" } } }
        }
    }
}"#,
    anatomy: "stepper::Root { Item { step, Trigger { Indicator {} Title {} Description {} } } Separator {} }",
    parts: &[
        PartRow {
            name: "stepper::Root / Item",
            role: "list/listitem",
            desc: "Tracks active step index and state.",
        },
        PartRow {
            name: "stepper::Trigger / Indicator / Title / Description / Separator",
            role: "button/span",
            desc: "Step controls and connector.",
        },
    ],
    props: &[PropRow {
        name: "orientation",
        ty: "StepperOrientation",
        default: "Horizontal",
        desc: "Horizontal or Vertical axis.",
    }],
    variants_info: &[
        PropRow {
            name: "StepperOrientation",
            ty: "enum",
            default: "Horizontal",
            desc: "Horizontal | Vertical",
        },
        PropRow {
            name: "StepState",
            ty: "enum",
            default: "derived",
            desc: "Pending | Active | Completed",
        },
    ],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-completed",
        values: "pending | active | completed",
        target: "stepper-item",
        desc: "Step progression state.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "stepper-trigger",
        behavior: "Activates clicked step.",
    }],
    a11y_notes: "Sets aria-current=\"step\" on the active list item.",
};

pub const SWITCHER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Scope Switcher",
    description: "Searchable workspace, tenant, or site switcher listbox with optional create, secondary, and manage footer actions.",
    badge: Some("Search"),
    styled_code: r#"use adoreka_kit::ui::switcher::{ScopeOption, ScopeSwitcher};
use dioxus::prelude::*;

#[component]
pub fn WorkspaceSwitcher() -> Element {
    let mut active = use_signal(|| "acme".to_owned());
    let options = vec![
        ScopeOption::new("acme", "Acme Corp").domain("acme.app").meta("Pro · 14"),
        ScopeOption::new("beta", "Beta Labs").domain("beta.io").meta("Free · 3"),
    ];
    rsx! {
        ScopeSwitcher {
            active_id: active.read().clone(),
            options,
            create_label: "New workspace".to_owned(),
            on_select: move |id| active.set(id),
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::switcher::{ScopeOption, ScopeSwitcher};
use dioxus::prelude::*;

#[component]
pub fn HeadlessScopeSwitcher() -> Element {
    let mut active = use_signal(|| "acme".to_owned());
    let options = vec![ScopeOption::new("acme", "Acme Corp")];
    rsx! { ScopeSwitcher { active_id: active.read().clone(), options, on_select: move |id| active.set(id) } }
}"#,
    anatomy: "ScopeSwitcher { options: Vec<ScopeOption>, active_id, group_label, create_label, manage_label, on_select }",
    parts: &[PartRow {
        name: "ScopeSwitcher",
        role: "button/listbox/option",
        desc: "Trigger, filter input, option list, and footer actions.",
    }],
    props: &[PropRow {
        name: "options",
        ty: "Vec<ScopeOption>",
        default: "required",
        desc: "Entries with id, label, domain, meta.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-open",
        values: "present",
        target: "scope-switcher",
        desc: "Popup state flag.",
    }],
    keys: &[KeyRow {
        key: "Escape",
        scope: "scope-switcher",
        behavior: "Closes switcher popover.",
    }],
    a11y_notes: "Links trigger to listbox via aria-controls and marks active option with aria-selected.",
};

pub const PAGINATION_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Pagination",
    description: "Numbered page navigation landmark with pure-Rust ellipsis window calculation, aria-current=\"page\", and link or button modes.",
    badge: Some("Pages"),
    styled_code: r#"use adoreka_kit::ui::pagination::{self, PaginationToken};
use dioxus::prelude::*;

#[component]
pub fn CatalogPagination() -> Element {
    let mut page = use_signal(|| 5_usize);
    let current = *page.read();
    rsx! {
        pagination::Root {
            pagination::Content {
                pagination::Item { pagination::Previous { disabled: current <= 1, on_select: move |()| page.set(current.saturating_sub(1).max(1)) } }
                for (i, tok) in pagination::pagination_pages(current, 12, 1).into_iter().enumerate() {
                    pagination::Item { key: "{i}",
                        match tok {
                            PaginationToken::Page(p) => rsx! { pagination::Link { active: p == current, on_select: move |()| page.set(p), "{p}" } },
                            PaginationToken::Ellipsis => rsx! { pagination::Ellipsis {} },
                        }
                    }
                }
                pagination::Item { pagination::Next { disabled: current >= 12, on_select: move |()| page.set((current + 1).min(12)) } }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::pagination;
use dioxus::prelude::*;

#[component]
pub fn HeadlessPagination() -> Element {
    rsx! {
        pagination::Root {
            pagination::Content {
                pagination::Item { pagination::Link { active: true, "1" } }
                pagination::Item { pagination::Link { active: false, "2" } }
            }
        }
    }
}"#,
    anatomy: "pagination::Root { Content { Item { Previous, Link { href, active, disabled }, Ellipsis, Next } } }",
    parts: &[
        PartRow {
            name: "pagination::Root",
            role: "navigation",
            desc: "Top-level <nav aria-label=\"Pagination\"> landmark.",
        },
        PartRow {
            name: "pagination::Link / Previous / Next",
            role: "link | button",
            desc: "Interactive page controls marking active page with aria-current=\"page\".",
        },
    ],
    props: &[PropRow {
        name: "sibling_count",
        ty: "usize",
        default: "1",
        desc: "Number of neighboring pages shown around current in pagination_pages().",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "pagination | -content | -item | -link | -previous | -next | -ellipsis",
        target: "all parts",
        desc: "Pagination styling slots.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "page buttons",
        behavior: "Activates selected page, previous, or next page.",
    }],
    a11y_notes: "Labels Previous/Next explicitly, hides ellipses with aria-hidden=\"true\", and marks the current page with aria-current=\"page\".",
};
