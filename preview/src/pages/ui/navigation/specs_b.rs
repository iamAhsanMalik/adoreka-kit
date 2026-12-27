//! Static API specs for Navigation & Menus (part 2: remaining 6 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const STEPPER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Stepper",
    description: "Accessible multi-step workflow progress list supporting Horizontal and Vertical orientations with pending/active/completed states.",
    badge: Some("H / V"),
    styled_code: "use adoreka_kit::ui::stepper::{self, StepperOrientation};\nrsx! { stepper::Root { active_step: None, default_step: 1, orientation: StepperOrientation::Horizontal, stepper::Item { step: 0, stepper::Trigger { stepper::Indicator { \"1\" } stepper::Title { \"Start\" } } } } }",
    headless_code: "// Semantic <ol><li> markup with zero CSS.",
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
    styled_code: "use adoreka_kit::ui::switcher::*;\nrsx! { ScopeSwitcher { active_id, options, on_select } }",
    headless_code: "// Same API without AdorekaStyles.",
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
    styled_code: "use adoreka_kit::ui::pagination::{self, PaginationToken};\nrsx! { pagination::Root { pagination::Content { pagination::Item { pagination::Link { active: true, \"1\" } } } } }",
    headless_code: "// Omit AdorekaStyles for raw <nav aria-label=\"Pagination\"> markup.",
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

pub const TABLE_PAGINATION_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Table Pagination",
    description: "Accessible <nav aria-label=\"Pagination\"> bar with live range summary, page-size selector, and first/prev/next/last controls.",
    badge: Some("Nav"),
    styled_code: "use adoreka_kit::ui::table_pagination::TablePaginationBar;\nrsx! { TablePaginationBar { page: 1, page_size: 15, total_items: 142, on_page_change } }",
    headless_code: "// Works unstyled without AdorekaStyles.",
    anatomy: "TablePaginationBar { page, page_size, total_items, page_size_options, item_label, on_page_change, on_page_size_change }",
    parts: &[PartRow {
        name: "TablePaginationBar",
        role: "navigation",
        desc: "Live summary, size select, and nav buttons.",
    }],
    props: &[PropRow {
        name: "page_size_options",
        ty: "Vec<usize>",
        default: "[8, 15, 25, 50]",
        desc: "Selectable page sizes.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "table-pagination-bar | -summary | -size | -first | -prev | -status | -next | -last",
        target: "all parts",
        desc: "Pagination slots.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "pagination buttons",
        behavior: "Jumps first, previous, next, or last page.",
    }],
    a11y_notes: "Announces range changes via aria-live=\"polite\" and labels every icon button.",
};

pub const TABS_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Tabs",
    description: "WAI-ARIA tablist supporting Horizontal and Vertical orientations, roving Arrow focus, disabled tabs, and keep_mounted panels.",
    badge: Some("H / V"),
    styled_code: "use adoreka_kit::ui::tabs;\nrsx! { tabs::Root { value: None, default_value: \"a\".into(), tabs::List { tabs::Tab { index: 0, value: \"a\", \"Tab A\" } } tabs::Panel { index: 0, value: \"a\", \"Panel A\" } } }",
    headless_code: "// Omit AdorekaStyles for raw role=\"tablist\".",
    anatomy: "tabs::Root { List { Tab { index, value, disabled } } Panel { index, value, keep_mounted } }",
    parts: &[
        PartRow {
            name: "tabs::Root / List",
            role: "tablist",
            desc: "Coordinates active tab and axis.",
        },
        PartRow {
            name: "tabs::Tab (Trigger) / Panel (Content)",
            role: "tab/tabpanel",
            desc: "Paired tab button and panel.",
        },
    ],
    props: &[
        PropRow {
            name: "horizontal",
            ty: "bool",
            default: "true",
            desc: "Horizontal or vertical axis.",
        },
        PropRow {
            name: "keep_mounted",
            ty: "bool",
            default: "false",
            desc: "Keeps inactive panel in DOM via hidden.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-orientation",
        values: "active|inactive / horizontal|vertical",
        target: "tabs-tab/panel",
        desc: "Tab state tokens.",
    }],
    keys: &[KeyRow {
        key: "Arrows / Home / End",
        scope: "tabs-tab",
        behavior: "Moves roving focus between tabs.",
    }],
    a11y_notes: "Automatically wires aria-controls, aria-labelledby, aria-selected, and aria-orientation.",
};

pub const TOOLBAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "Toolbar",
    description: "Grouping role=\"toolbar\" container supporting horizontal and vertical layouts with roving tabindex and perpendicular separators.",
    badge: Some("Roving"),
    styled_code: "use adoreka_kit::ui::toolbar;\nrsx! { toolbar::Root { aria_label: \"Actions\", toolbar::Button { index: 0, \"Undo\" } toolbar::Separator {} toolbar::Button { index: 1, \"Redo\" } } }",
    headless_code: "// Works with zero CSS.",
    anatomy: "toolbar::Root { Button { index, disabled, on_click } Separator {} }",
    parts: &[
        PartRow { name: "toolbar::Root", role: "toolbar", desc: "Manages axis and roving focus." },
        PartRow {
            name: "toolbar::Button / Separator",
            role: "button/separator",
            desc: "Focusable actions and perpendicular divider.",
        },
    ],
    props: &[PropRow {
        name: "horizontal",
        ty: "ReadSignal<bool>",
        default: "true",
        desc: "Navigation axis.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-orientation / data-disabled",
        values: "horizontal | vertical",
        target: "toolbar",
        desc: "Layout tokens.",
    }],
    keys: &[KeyRow {
        key: "Arrows / Home / End",
        scope: "toolbar-button",
        behavior: "Moves roving focus inside toolbar.",
    }],
    a11y_notes: "Automatically sets separator aria-orientation perpendicular to the toolbar axis.",
};

pub const USER_MENU_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Navigation & Menus · adoreka-headless",
    title: "User Menu",
    description: "Account profile dropdown displaying avatar or derived initials, name, email, role badge, action items, and sign-out.",
    badge: Some("Profile"),
    styled_code: "use adoreka_kit::ui::user_menu::*;\nrsx! { UserMenu { profile, items, on_action, on_sign_out } }",
    headless_code: "// Same API without AdorekaStyles.",
    anatomy: "UserMenu { profile: UserProfileInfo, items: Vec<UserMenuItem>, default_open, on_action, on_sign_out }",
    parts: &[PartRow {
        name: "UserMenu",
        role: "button/menu/menuitem",
        desc: "Profile trigger, header, items, and sign-out.",
    }],
    props: &[PropRow {
        name: "profile",
        ty: "UserProfileInfo",
        default: "required",
        desc: "Name, email, optional role/initials/avatar_url.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-open",
        values: "present",
        target: "user-menu",
        desc: "Open state flag.",
    }],
    keys: &[KeyRow {
        key: "Escape",
        scope: "user-menu",
        behavior: "Dismisses profile popup menu.",
    }],
    a11y_notes: "Emits aria-haspopup=\"menu\", aria-expanded, and alt text when avatar_url is provided.",
};
