//! Shared core utilities for all `adoreka-headless` primitives.

pub mod attributes;
pub mod dom;
pub mod events;
pub mod floating;
pub mod hooks;
pub mod render;
pub mod roving;
pub(crate) mod sanitize;

pub use attributes::{ContentAlign, ContentSide, aria_bool, data_flag, merge_attributes};
pub use dom::{ImageLoadStatus, clamp_point_to_viewport, copy_text_to_clipboard};
pub use events::{ChangeEventDetails, push_flag_attr};
pub use floating::{
    FloatingOptions, FloatingPlacement, Rect, compute_floating_position, use_floating,
    use_floating_point,
};
pub use hooks::{
    AnimatedOpen, Controlled, use_animated_open, use_controlled, use_effect_with_cleanup,
    use_escape_layer, use_focus_trap, use_global_escape_listener, use_global_keydown_listener,
    use_global_shortcut, use_id_or, use_outside_dismiss, use_outside_dismiss_when,
    use_outside_scroll_lock, use_unique_id,
};
pub use render::{HeadingLevel, TransitionStatus};
pub use roving::{
    Orientation, RovingState, roving_first_enabled, roving_last_enabled, roving_next_enabled,
    roving_next_index, use_roving_state,
};
