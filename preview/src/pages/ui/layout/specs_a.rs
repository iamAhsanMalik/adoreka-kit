//! Static API specs for Layout & Shell (part 1: first 7 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const ACCORDION_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Accordion",
    description: "Single- or multi-expand accordion with optional collapsible lock, orientation axis, and roving Arrow navigation.",
    badge: Some("S / M"),
    styled_code: "use adoreka_kit::ui::accordion;\nrsx! { accordion::Root { allow_multiple_open: false, accordion::Item { index: 0, accordion::Header { accordion::Trigger { \"Title\" } } accordion::Content { \"Body\" } } } }",
    headless_code: "// Omit AdorekaStyles for unstyled disclosure sections.",
    anatomy: "accordion::Root { Item { Header { Trigger {} } Content (Panel) {} } }",
    parts: &[
        PartRow {
            name: "accordion::Root / Item",
            role: "div",
            desc: "Tracks expanded indices and orientation.",
        },
        PartRow {
            name: "accordion::Header / Trigger / Content",
            role: "h3/button/region",
            desc: "Semantic disclosure parts.",
        },
    ],
    props: &[
        PropRow {
            name: "allow_multiple_open",
            ty: "bool",
            default: "false",
            desc: "Permits multiple open panels.",
        },
        PropRow {
            name: "collapsible",
            ty: "bool",
            default: "true",
            desc: "Allows closing last open item.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-open / data-orientation",
        values: "open|closed",
        target: "accordion-item",
        desc: "State tokens.",
    }],
    keys: &[KeyRow {
        key: "Arrows / Home / End",
        scope: "accordion-trigger",
        behavior: "Moves focus between triggers.",
    }],
    a11y_notes: "Links triggers and regions via aria-controls and aria-labelledby.",
};

pub const APP_SHELL_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "App Shell",
    description: "Full-application structural frame hosting sidebar, topbar, main, mobile bottom nav, RTL dir, and full_bleed modes.",
    badge: Some("Frame"),
    styled_code: "use adoreka_kit::ui::app_shell::AppShell;\nrsx! { AppShell { sidebar, topbar, bottom_nav, /* main children */ } }",
    headless_code: "// Pure landmark layout with zero CSS.",
    anatomy: "AppShell { sidebar?, topbar?, bottom_nav?, rtl, full_bleed, mobile_menu_open, children }",
    parts: &[PartRow {
        name: "AppShell",
        role: "aside/main",
        desc: "Application landmarks and mobile overlay backdrop.",
    }],
    props: &[
        PropRow {
            name: "rtl / full_bleed",
            ty: "bool",
            default: "false",
            desc: "RTL direction and edge-to-edge padding toggle.",
        },
        PropRow {
            name: "mobile_menu_open",
            ty: "bool",
            default: "false",
            desc: "Shows mobile drawer backdrop.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-rtl / data-full-bleed / data-mobile-menu-open",
        values: "present",
        target: "app-shell",
        desc: "Layout flags.",
    }],
    keys: &[KeyRow {
        key: "Escape",
        scope: "app-shell-backdrop",
        behavior: "Closes mobile sidebar overlay.",
    }],
    a11y_notes: "Provides labelled <aside> and <main> landmarks natively.",
};

pub const ASPECT_RATIO_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Aspect Ratio",
    description: "Responsive container locking media proportions via CSS aspect-ratio (sanitizes non-finite/non-positive values to 1.0).",
    badge: Some("Ratio"),
    styled_code: "use adoreka_kit::ui::aspect_ratio;\nrsx! { aspect_ratio::Root { ratio: 16.0 / 9.0, img { src: \"...\", alt: \"Preview\" } } }",
    headless_code: "// Sets inline aspect-ratio CSS directly.",
    anatomy: "aspect_ratio::Root { ratio: f64, children }",
    parts: &[PartRow {
        name: "aspect_ratio::Root",
        role: "div",
        desc: "Responsive aspect-locked wrapper.",
    }],
    props: &[PropRow { name: "ratio", ty: "f64", default: "1.0", desc: "Width / height ratio." }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "aspect-ratio",
        target: "div",
        desc: "Container slot.",
    }],
    keys: &[],
    a11y_notes: "Pure layout wrapper; always ensure child images supply alt text.",
};

pub const COLLAPSIBLE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Collapsible",
    description: "Single expandable disclosure control supporting controlled/uncontrolled state and optional keep_mounted DOM retention.",
    badge: Some("ARIA"),
    styled_code: "use adoreka_kit::ui::collapsible;\nrsx! { collapsible::Root { open: None, default_open: true, collapsible::Trigger { \"Toggle\" } collapsible::Content { \"Body\" } } }",
    headless_code: "// Works with zero CSS.",
    anatomy: "collapsible::Root { Trigger {} Content (Panel) {} }",
    parts: &[
        PartRow {
            name: "collapsible::Root / Trigger",
            role: "button",
            desc: "State and disclosure button.",
        },
        PartRow {
            name: "collapsible::Content (Panel)",
            role: "div",
            desc: "Controlled content panel.",
        },
    ],
    props: &[PropRow {
        name: "keep_mounted",
        ty: "bool",
        default: "false",
        desc: "Keeps DOM mounted via hidden attribute.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-open / data-closed",
        values: "open|closed",
        target: "collapsible",
        desc: "Visibility flags.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "collapsible-trigger",
        behavior: "Toggles panel visibility.",
    }],
    a11y_notes: "Sets aria-expanded and aria-controls automatically.",
};

pub const DOCK_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Dock",
    description: "IDE-style dockable workspace panes with tabs, zoom/close controls, and pure-Rust encode_layout/decode_layout helpers.",
    badge: Some("H / V"),
    styled_code: "use adoreka_kit::ui::dock;\nrsx! { dock::Root { dock::Split { dock::Pane { dock::Header { dock::TabList { dock::Tab { active: true, \"Tab\" } } } dock::Panel { \"Body\" } } } } }",
    headless_code: "// Works unstyled or with AdorekaStyles.",
    anatomy: "dock::Root { Split { Pane { Header { TabList { Tab {} } ZoomButton {} CloseButton {} } Panel {} } } }",
    parts: &[
        PartRow {
            name: "dock::Root / Split / Pane / Header",
            role: "div/section",
            desc: "Layout tree containers.",
        },
        PartRow {
            name: "dock::TabList / Tab / Panel / ZoomButton / CloseButton",
            role: "tablist/tab/tabpanel/button",
            desc: "Pane tabs and actions.",
        },
    ],
    props: &[PropRow {
        name: "Split::orientation",
        ty: "DockOrientation",
        default: "Horizontal",
        desc: "Horizontal or Vertical split.",
    }],
    variants_info: &[PropRow {
        name: "DockOrientation",
        ty: "enum",
        default: "Horizontal",
        desc: "Horizontal | Vertical",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-orientation / data-active",
        values: "horizontal|vertical",
        target: "dock-split/tab",
        desc: "Axis and active tab.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "dock-tab / zoom / close",
        behavior: "Selects tab or toggles pane state.",
    }],
    a11y_notes: "ZoomButton toggles aria-pressed and switches accessible label between Maximize/Restore pane.",
};

pub const GRID_LAYOUT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Grid Layout",
    description: "12-column (configurable) CSS-grid dashboard container with pure-Rust clamp/nudge/resize rectangle helpers and accessible handles.",
    badge: Some("12-col"),
    styled_code: "use adoreka_kit::ui::grid_layout::{self, GridItemRect};\nrsx! { grid_layout::Root { columns: 12, grid_layout::Item { rect: GridItemRect::new(0, 0, 6, 1), \"Widget\" } } }",
    headless_code: "// Pure CSS Grid coordinates.",
    anatomy: "grid_layout::Root { columns, Item { rect: GridItemRect, Handle {} ResizeHandle {} } }",
    parts: &[
        PartRow {
            name: "grid_layout::Root / Item",
            role: "div",
            desc: "Grid container and placed widget cell.",
        },
        PartRow {
            name: "grid_layout::Handle / ResizeHandle",
            role: "button",
            desc: "Keyboard/pointer move and resize buttons.",
        },
    ],
    props: &[PropRow {
        name: "columns / rect",
        ty: "usize / GridItemRect",
        default: "12 / required",
        desc: "Column count and cell placement.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-columns",
        values: "integer",
        target: "grid-layout",
        desc: "Active grid columns.",
    }],
    keys: &[KeyRow {
        key: "Focus / Enter",
        scope: "grid-layout-handle / resize",
        behavior: "Accessible move/resize affordances.",
    }],
    a11y_notes: "Move and resize handles are semantic <button> elements with descriptive aria-labels.",
};

pub const PAGE_HEADER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Page Header",
    description: "Semantic <header> landmark supporting Standard, Compact, and Hero variants, breadcrumbs, back button, badge, and action slots.",
    badge: Some("3 vars"),
    styled_code: "use adoreka_kit::ui::page_header::*;\nrsx! { PageHeader { variant: PageHeaderVariant::Standard, title: \"Overview\", badge: Some(\"v0.1\".into()), bordered: true } }",
    headless_code: "// Semantic <header>/<nav>/<h1> with zero CSS.",
    anatomy: "PageHeader { variant, breadcrumbs, on_back, icon, title, badge, description, center, actions, children }",
    parts: &[PartRow {
        name: "PageHeader",
        role: "header/nav/h1",
        desc: "Structured page heading region.",
    }],
    props: &[PropRow {
        name: "variant",
        ty: "PageHeaderVariant",
        default: "Standard",
        desc: "Standard, Compact, or Hero.",
    }],
    variants_info: &[PropRow {
        name: "PageHeaderVariant",
        ty: "enum",
        default: "Standard",
        desc: "Standard | Compact | Hero",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-variant / data-bordered / data-sticky",
        values: "standard|compact|hero",
        target: "page-header",
        desc: "Layout tokens.",
    }],
    keys: &[],
    a11y_notes: "Marks current breadcrumb via aria-current=\"page\" and back button with aria-label.",
};
