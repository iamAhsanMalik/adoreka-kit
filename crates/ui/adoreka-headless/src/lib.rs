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
    AnimatedOpen, ContentAlign, ContentSide, Controlled, ImageLoadStatus, Orientation,
    clamp_point_to_viewport, data_flag, merge_attributes, roving_next_index, use_animated_open,
    use_controlled, use_effect_with_cleanup, use_focus_trap, use_global_escape_listener,
    use_global_keydown_listener, use_global_shortcut, use_id_or, use_outside_dismiss,
    use_outside_scroll_lock, use_unique_id,
};

pub use primitives::{
    accordion, alert, alert_dialog, aspect_ratio, avatar, checkbox, collapsible, dialog, kbd,
    label, meter, popover, progress, radio_group, separator, spinner, switch, tabs, toggle,
    toggle_group, tooltip,
};

// PascalCase module aliases match upstream DioxusLabs/components naming conventions.
pub use primitives::accordion as Accordion;
pub use primitives::alert as Alert;
pub use primitives::alert_dialog as AlertDialog;
pub use primitives::aspect_ratio as AspectRatio;
pub use primitives::avatar as Avatar;
pub use primitives::checkbox as Checkbox;
pub use primitives::collapsible as Collapsible;
pub use primitives::dialog as Dialog;
pub use primitives::kbd as Kbd;
pub use primitives::label as Label;
pub use primitives::meter as Meter;
pub use primitives::popover as Popover;
pub use primitives::progress as Progress;
pub use primitives::radio_group as RadioGroup;
pub use primitives::separator as Separator;
pub use primitives::spinner as Spinner;
pub use primitives::switch as Switch;
pub use primitives::tabs as Tabs;
pub use primitives::toggle as Toggle;
pub use primitives::toggle_group as ToggleGroup;
pub use primitives::tooltip as Tooltip;

/// Common non-colliding imports for `adoreka-headless` consumers.
pub mod prelude {
    pub use crate::core::{
        ContentAlign, ContentSide, ImageLoadStatus, Orientation, clamp_point_to_viewport,
        data_flag, merge_attributes, roving_next_index, use_animated_open, use_controlled,
        use_focus_trap, use_global_escape_listener, use_global_keydown_listener,
        use_global_shortcut, use_id_or, use_outside_dismiss, use_outside_scroll_lock,
        use_unique_id,
    };
    pub use crate::primitives::alert::AlertVariant;
    pub use crate::primitives::avatar::AvatarState;
    pub use crate::primitives::checkbox::CheckboxState;
    pub use crate::primitives::{
        accordion, alert, alert_dialog, aspect_ratio, avatar, checkbox, collapsible, dialog, kbd,
        label, meter, popover, progress, radio_group, separator, spinner, switch, tabs, toggle,
        toggle_group, tooltip,
    };
}
