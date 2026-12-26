//! Shared core utilities for all `adoreka-headless` primitives.

pub mod attributes;
pub mod dom;
pub mod hooks;
pub mod roving;

pub use attributes::{ContentAlign, ContentSide, aria_bool, data_flag, merge_attributes};
pub use dom::{ImageLoadStatus, clamp_point_to_viewport, copy_text_to_clipboard};
pub use hooks::{
    AnimatedOpen, Controlled, use_animated_open, use_controlled, use_effect_with_cleanup,
    use_focus_trap, use_global_escape_listener, use_global_keydown_listener, use_global_shortcut,
    use_id_or, use_outside_dismiss, use_outside_scroll_lock, use_unique_id,
};
pub use roving::{Orientation, roving_next_index};
