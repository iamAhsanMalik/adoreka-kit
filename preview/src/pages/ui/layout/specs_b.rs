//! Static API specs for Layout & Shell (part 2: remaining 6 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const RESIZABLE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Resizable",
    description: "Keyboard-accessible split-pane layout with horizontal/vertical orientation, min/max clamping, and role=\"separator\" drag handle.",
    badge: Some("H / V"),
    styled_code: "use adoreka_kit::ui::resizable::{self, Orientation};\nrsx! { resizable::Group { orientation: Orientation::Horizontal, resizable::Panel { primary: true, \"Left\" } resizable::Handle {} resizable::Panel { \"Right\" } } }",
    headless_code: "// Works with zero CSS.",
    anatomy: "resizable::Group { Panel { primary } Handle {} Panel {} }",
    parts: &[
        PartRow {
            name: "resizable::Group / Panel",
            role: "div",
            desc: "Flex split container and panels.",
        },
        PartRow {
            name: "resizable::Handle",
            role: "separator",
            desc: "Focusable arrow-key split handle.",
        },
    ],
    props: &[PropRow {
        name: "default_size / min_size / max_size",
        ty: "f64",
        default: "50 / 15 / 85",
        desc: "Primary panel percentage bounds.",
    }],
    variants_info: &[PropRow {
        name: "Orientation",
        ty: "enum",
        default: "Horizontal",
        desc: "Horizontal | Vertical",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-orientation / data-primary",
        values: "horizontal|vertical",
        target: "resizable-group/panel",
        desc: "Axis and primary panel.",
    }],
    keys: &[KeyRow {
        key: "Arrow keys",
        scope: "resizable-handle",
        behavior: "Steps split percentage within bounds.",
    }],
    a11y_notes: "Handle emits role=\"separator\", aria-orientation, aria-valuemin, aria-valuemax, and aria-valuenow.",
};

pub const SCROLL_AREA_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Scroll Area",
    description: "Scrollable overflow container supporting Vertical, Horizontal, and Both axes plus Auto/Always/Hidden scrollbar policies.",
    badge: Some("3 dirs"),
    styled_code: "use adoreka_kit::ui::scroll_area::{self, ScrollDirection, ScrollType};\nrsx! { scroll_area::Root { direction: ScrollDirection::Vertical, scroll_type: ScrollType::Auto, /* content */ } }",
    headless_code: "// Emits overflow style and data tokens directly.",
    anatomy: "scroll_area::Root { direction, scroll_type, always_show_scrollbars, children }",
    parts: &[PartRow {
        name: "scroll_area::Root",
        role: "div",
        desc: "Overflow viewport container.",
    }],
    props: &[PropRow {
        name: "direction / scroll_type",
        ty: "ScrollDirection / ScrollType",
        default: "Both / Auto",
        desc: "Axis and scrollbar policy.",
    }],
    variants_info: &[
        PropRow {
            name: "ScrollDirection",
            ty: "enum",
            default: "Both",
            desc: "Vertical | Horizontal | Both",
        },
        PropRow { name: "ScrollType", ty: "enum", default: "Auto", desc: "Auto | Always | Hidden" },
    ],
    data_attrs: &[DataAttrRow {
        attr: "data-direction / data-scroll-type",
        values: "vertical|horizontal|both",
        target: "scroll-area",
        desc: "Scroll config tokens.",
    }],
    keys: &[],
    a11y_notes: "Add tabindex=\"0\" when a scrollable region contains no interactive elements (WCAG 2.1.1).",
};

pub const SEPARATOR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Separator",
    description: "Horizontal or vertical divider switching cleanly between semantic role=\"separator\" and decorative role=\"none\".",
    badge: Some("H / V"),
    styled_code: "use adoreka_kit::ui::separator;\nrsx! { separator::Root { horizontal: true, decorative: false } }",
    headless_code: "// Zero CSS required.",
    anatomy: "separator::Root { horizontal, decorative }",
    parts: &[PartRow {
        name: "separator::Root",
        role: "separator|none",
        desc: "Structural or decorative rule.",
    }],
    props: &[PropRow {
        name: "horizontal / decorative",
        ty: "bool",
        default: "true / false",
        desc: "Axis and ARIA role switch.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-orientation",
        values: "horizontal | vertical",
        target: "separator",
        desc: "Divider axis.",
    }],
    keys: &[],
    a11y_notes: "Omits aria-orientation when decorative=true (role=\"none\").",
};

pub const SIDEBAR_FRAME_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Sidebar Frame",
    description: "Grouped <nav> sidebar shell supporting brand, header, sections with badges/icons, collapsed rail state, and footer.",
    badge: Some("Nav"),
    styled_code: "use adoreka_kit::ui::sidebar_frame::*;\nrsx! { SidebarFrame { sections, on_navigate } }",
    headless_code: "// Pure semantic <nav>/<ul>/<li> markup.",
    anatomy: "SidebarFrame { brand?, header?, sections: Vec<SidebarNavSection>, footer?, collapsed, on_navigate }",
    parts: &[PartRow {
        name: "SidebarFrame",
        role: "navigation",
        desc: "Landmark wrapping grouped nav lists.",
    }],
    props: &[PropRow {
        name: "collapsed",
        ty: "bool",
        default: "false",
        desc: "Emits data-collapsed rail state.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-collapsed / data-active",
        values: "present",
        target: "sidebar-frame/link",
        desc: "Rail and active link flags.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "sidebar-frame-link",
        behavior: "Triggers on_navigate with item id.",
    }],
    a11y_notes: "Marks active item via aria-current=\"page\" and hides decorative icons.",
};

pub const STATUS_BAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Status Bar",
    description: "Application footer bar exposing role=\"status\" with Start, Center, and End alignment sections and vertical separators.",
    badge: Some("Status"),
    styled_code: "use adoreka_kit::ui::status_bar::{self, StatusSectionAlign};\nrsx! { status_bar::Root { status_bar::Section { align: StatusSectionAlign::Start, status_bar::Item { \"Ready\" } } } }",
    headless_code: "// Works with zero CSS.",
    anatomy: "status_bar::Root { Section { align, Item {} Separator {} } }",
    parts: &[
        PartRow { name: "status_bar::Root", role: "status", desc: "Footer status region." },
        PartRow {
            name: "status_bar::Section / Item / Separator",
            role: "div/span",
            desc: "Aligned readout groups.",
        },
    ],
    props: &[PropRow {
        name: "Section::align",
        ty: "StatusSectionAlign",
        default: "Start",
        desc: "Start, Center, or End.",
    }],
    variants_info: &[PropRow {
        name: "StatusSectionAlign",
        ty: "enum",
        default: "Start",
        desc: "Start | Center | End",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-align",
        values: "start | center | end",
        target: "status-bar-section",
        desc: "Alignment token.",
    }],
    keys: &[],
    a11y_notes: "Uses <footer> with role=\"status\" for non-intrusive status announcements.",
};

pub const TOPBAR_FRAME_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Topbar Frame",
    description: "Application banner header (<header role=\"banner\">) hosting sidebar toggle, switcher, command search trigger, and mobile controls.",
    badge: Some("Banner"),
    styled_code: "use adoreka_kit::ui::topbar_frame::TopbarFrame;\nrsx! { TopbarFrame { on_toggle_sidebar, on_open_command_palette, right } }",
    headless_code: "// Pure banner landmark with zero CSS.",
    anatomy: "TopbarFrame { switcher?, left?, center?, right?, on_toggle_sidebar?, on_open_command_palette? }",
    parts: &[PartRow {
        name: "TopbarFrame",
        role: "banner",
        desc: "Header container with left/center/right slots.",
    }],
    props: &[PropRow {
        name: "sidebar_collapsed / hide_mobile_search",
        ty: "bool",
        default: "false",
        desc: "Responsive state flags.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-sidebar-collapsed / data-hide-mobile-search",
        values: "present",
        target: "topbar-frame",
        desc: "Header state flags.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "topbar-frame-search",
        behavior: "Invokes command palette callback.",
    }],
    a11y_notes: "Sidebar toggle binds aria-pressed and switches accessible label dynamically.",
};
