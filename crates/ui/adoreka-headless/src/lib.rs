//! Headless, zero-CSS, WAI-ARIA-compliant UI primitives for Dioxus 0.8.
//!
//! All primitives ship zero CSS opinions and expose semantic roles, keyboard
//! navigation, roving tabindex, focus trapping, and `data-*` state attributes.
//! Browser side effects use typed `web-sys` RAII guards gated to `wasm32` (zero
//! `document::eval`).

#![forbid(unsafe_code)]

pub mod core;
pub mod primitives;

pub use adoreka_attributes;
pub use core::{
    AnimatedOpen, ContentAlign, ContentSide, Controlled, ImageLoadStatus, Orientation, aria_bool,
    clamp_point_to_viewport, data_flag, merge_attributes, roving_next_index, use_animated_open,
    use_controlled, use_effect_with_cleanup, use_focus_trap, use_global_escape_listener,
    use_global_keydown_listener, use_global_shortcut, use_id_or, use_outside_dismiss,
    use_outside_scroll_lock, use_unique_id,
};

pub use primitives::{
    accordion, alert, alert_dialog, aspect_ratio, avatar, breadcrumb, checkbox, collapsible,
    combobox, context_menu, dialog, drawer, dropdown_menu, field, fieldset, hover_card, kbd, label,
    listbox, menubar, meter, navbar, number_field, otp_input, popover, portal, progress,
    radio_group, rating, scroll_area, search_field, select, separator, slider, spinner, switch,
    tabs, tag_group, time_field, toggle, toggle_group, toolbar, tooltip,
};

// PascalCase module aliases match upstream DioxusLabs/components naming conventions.
pub use primitives::accordion as Accordion;
pub use primitives::alert as Alert;
pub use primitives::alert_dialog as AlertDialog;
pub use primitives::aspect_ratio as AspectRatio;
pub use primitives::avatar as Avatar;
pub use primitives::breadcrumb as Breadcrumb;
pub use primitives::checkbox as Checkbox;
pub use primitives::collapsible as Collapsible;
pub use primitives::combobox as Combobox;
pub use primitives::context_menu as ContextMenu;
pub use primitives::dialog as Dialog;
pub use primitives::drawer as Drawer;
pub use primitives::dropdown_menu as DropdownMenu;
pub use primitives::field as Field;
pub use primitives::fieldset as Fieldset;
pub use primitives::hover_card as HoverCard;
pub use primitives::kbd as Kbd;
pub use primitives::label as Label;
pub use primitives::listbox as Listbox;
pub use primitives::menubar as Menubar;
pub use primitives::meter as Meter;
pub use primitives::navbar as Navbar;
pub use primitives::number_field as NumberField;
pub use primitives::otp_input as OtpInput;
pub use primitives::popover as Popover;
pub use primitives::portal as Portal;
pub use primitives::progress as Progress;
pub use primitives::radio_group as RadioGroup;
pub use primitives::rating as Rating;
pub use primitives::scroll_area as ScrollArea;
pub use primitives::search_field as SearchField;
pub use primitives::select as Select;
pub use primitives::separator as Separator;
pub use primitives::slider as Slider;
pub use primitives::spinner as Spinner;
pub use primitives::switch as Switch;
pub use primitives::tabs as Tabs;
pub use primitives::tag_group as TagGroup;
pub use primitives::time_field as TimeField;
pub use primitives::toggle as Toggle;
pub use primitives::toggle_group as ToggleGroup;
pub use primitives::toolbar as Toolbar;
pub use primitives::tooltip as Tooltip;

pub use primitives::combobox::default_combobox_filter;
pub use primitives::drawer::DrawerSide;
pub use primitives::otp_input::OtpPattern;
pub use primitives::portal::{PortalId, use_portal};
pub use primitives::scroll_area::{ScrollDirection, ScrollType};
pub use primitives::search_field::{FilterPosition, IconPosition, ScopeStyle};
pub use primitives::time_field::{TimeSegmentKind, TimeValue};

/// Common non-colliding imports for `adoreka-headless` consumers.
pub mod prelude {
    pub use crate::core::{
        ContentAlign, ContentSide, ImageLoadStatus, Orientation, aria_bool,
        clamp_point_to_viewport, data_flag, merge_attributes, roving_next_index, use_animated_open,
        use_controlled, use_focus_trap, use_global_escape_listener, use_global_keydown_listener,
        use_global_shortcut, use_id_or, use_outside_dismiss, use_outside_scroll_lock,
        use_unique_id,
    };
    pub use crate::primitives::alert::AlertVariant;
    pub use crate::primitives::avatar::AvatarState;
    pub use crate::primitives::checkbox::CheckboxState;
    pub use crate::primitives::combobox::default_combobox_filter;
    pub use crate::primitives::drawer::DrawerSide;
    pub use crate::primitives::otp_input::OtpPattern;
    pub use crate::primitives::portal::{PortalId, use_portal};
    pub use crate::primitives::scroll_area::{ScrollDirection, ScrollType};
    pub use crate::primitives::search_field::{FilterPosition, IconPosition, ScopeStyle};
    pub use crate::primitives::time_field::{TimeSegmentKind, TimeValue};
    pub use crate::primitives::{
        accordion, alert, alert_dialog, aspect_ratio, avatar, breadcrumb, checkbox, collapsible,
        combobox, context_menu, dialog, drawer, dropdown_menu, field, fieldset, hover_card, kbd,
        label, listbox, menubar, meter, navbar, number_field, otp_input, popover, portal, progress,
        radio_group, rating, scroll_area, search_field, select, separator, slider, spinner, switch,
        tabs, tag_group, time_field, toggle, toggle_group, toolbar, tooltip,
    };
}
