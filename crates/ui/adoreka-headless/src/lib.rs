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
    accordion, alert, alert_dialog, aspect_ratio, avatar, breadcrumb, calendar, carousel, checkbox,
    collapsible, color_picker, combobox, command, context_menu, date_picker, description_list,
    dialog, diff, dock, drag_and_drop_list, drawer, dropdown_menu, editor, field, fieldset,
    grid_layout, hover_card, kbd, label, listbox, menubar, meter, navbar, number_field, otp_input,
    popover, portal, progress, radio_group, rating, resizable, scroll_area, search_field, select,
    separator, slider, spinner, status_bar, stepper, switch, tabs, tag_group, theme, time_field,
    toast, toggle, toggle_group, toolbar, tooltip, tree_view, virtual_list,
};

// PascalCase module aliases match upstream DioxusLabs/components naming conventions.
pub use primitives::accordion as Accordion;
pub use primitives::alert as Alert;
pub use primitives::alert_dialog as AlertDialog;
pub use primitives::aspect_ratio as AspectRatio;
pub use primitives::avatar as Avatar;
pub use primitives::breadcrumb as Breadcrumb;
pub use primitives::calendar as Calendar;
pub use primitives::carousel as Carousel;
pub use primitives::checkbox as Checkbox;
pub use primitives::collapsible as Collapsible;
pub use primitives::color_picker as ColorPicker;
pub use primitives::combobox as Combobox;
pub use primitives::command as Command;
pub use primitives::context_menu as ContextMenu;
pub use primitives::date_picker as DatePicker;
pub use primitives::description_list as DescriptionList;
pub use primitives::dialog as Dialog;
pub use primitives::diff as Diff;
pub use primitives::dock as Dock;
pub use primitives::drag_and_drop_list as DragAndDropList;
pub use primitives::drawer as Drawer;
pub use primitives::dropdown_menu as DropdownMenu;
pub use primitives::editor as Editor;
pub use primitives::field as Field;
pub use primitives::fieldset as Fieldset;
pub use primitives::grid_layout as GridLayout;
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
pub use primitives::resizable as Resizable;
pub use primitives::scroll_area as ScrollArea;
pub use primitives::search_field as SearchField;
pub use primitives::select as Select;
pub use primitives::separator as Separator;
pub use primitives::slider as Slider;
pub use primitives::spinner as Spinner;
pub use primitives::status_bar as StatusBar;
pub use primitives::stepper as Stepper;
pub use primitives::switch as Switch;
pub use primitives::tabs as Tabs;
pub use primitives::tag_group as TagGroup;
pub use primitives::theme as Theme;
pub use primitives::time_field as TimeField;
pub use primitives::toast as Toast;
pub use primitives::toggle as Toggle;
pub use primitives::toggle_group as ToggleGroup;
pub use primitives::toolbar as Toolbar;
pub use primitives::tooltip as Tooltip;
pub use primitives::tree_view as TreeView;
pub use primitives::virtual_list as VirtualList;

pub use primitives::calendar::{CalendarDate, DateRange};
pub use primitives::color_picker::HsvColor;
pub use primitives::combobox::default_combobox_filter;
pub use primitives::diff::compute_line_diff;
pub use primitives::dock::DockLayoutState;
pub use primitives::drawer::DrawerSide;
pub use primitives::grid_layout::GridItemRect;
pub use primitives::otp_input::OtpPattern;
pub use primitives::portal::{PortalId, use_portal};
pub use primitives::scroll_area::{ScrollDirection, ScrollType};
pub use primitives::search_field::{FilterPosition, IconPosition, ScopeStyle};
pub use primitives::theme::{ThemeMode, use_theme};
pub use primitives::time_field::{TimeSegmentKind, TimeValue};
pub use primitives::toast::{
    ToastOptions, ToastPosition, ToastType, ToastUpdate, ToastVariant, Toasts, use_toast,
};
pub use primitives::virtual_list::virtual_range;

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
    pub use crate::primitives::calendar::{CalendarDate, DateRange};
    pub use crate::primitives::carousel::CarouselOrientation;
    pub use crate::primitives::checkbox::CheckboxState;
    pub use crate::primitives::color_picker::HsvColor;
    pub use crate::primitives::combobox::default_combobox_filter;
    pub use crate::primitives::diff::{DiffLineKind, DiffMode, compute_line_diff};
    pub use crate::primitives::dock::DockLayoutState;
    pub use crate::primitives::drawer::DrawerSide;
    pub use crate::primitives::grid_layout::GridItemRect;
    pub use crate::primitives::otp_input::OtpPattern;
    pub use crate::primitives::portal::{PortalId, use_portal};
    pub use crate::primitives::scroll_area::{ScrollDirection, ScrollType};
    pub use crate::primitives::search_field::{FilterPosition, IconPosition, ScopeStyle};
    pub use crate::primitives::status_bar::StatusSectionAlign;
    pub use crate::primitives::stepper::{StepState, StepperOrientation};
    pub use crate::primitives::theme::{ThemeMode, use_theme};
    pub use crate::primitives::time_field::{TimeSegmentKind, TimeValue};
    pub use crate::primitives::toast::{
        ToastOptions, ToastPosition, ToastType, ToastUpdate, ToastVariant, Toasts, use_toast,
    };
    pub use crate::primitives::virtual_list::virtual_range;
    pub use crate::primitives::{
        accordion, alert, alert_dialog, aspect_ratio, avatar, breadcrumb, calendar, carousel,
        checkbox, collapsible, color_picker, combobox, command, context_menu, date_picker,
        description_list, dialog, diff, dock, drag_and_drop_list, drawer, dropdown_menu, editor,
        field, fieldset, grid_layout, hover_card, kbd, label, listbox, menubar, meter, navbar,
        number_field, otp_input, popover, portal, progress, radio_group, rating, resizable,
        scroll_area, search_field, select, separator, slider, spinner, status_bar, stepper, switch,
        tabs, tag_group, theme, time_field, toast, toggle, toggle_group, toolbar, tooltip,
        tree_view, virtual_list,
    };
}
