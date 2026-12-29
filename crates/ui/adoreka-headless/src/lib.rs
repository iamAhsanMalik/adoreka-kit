//! Headless, zero-CSS, WAI-ARIA-compliant UI primitives for Dioxus 0.8.
//!
//! All primitives ship zero CSS opinions and expose semantic roles, keyboard
//! navigation, roving tabindex, focus trapping, and `data-*` state attributes.
//! Browser side effects use typed `web-sys` RAII guards gated to `wasm32` (zero
//! `document::eval`).

#![forbid(unsafe_code)]
// Date math, color conversion, media duration, and pointer geometry intentionally cast numeric types.
#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::cast_sign_loss)]

mod aliases;
pub mod core;
pub mod prelude;
pub mod primitives;

pub use adoreka_attributes;
#[cfg(any(
    feature = "core",
    feature = "forms",
    feature = "data",
    feature = "media",
    feature = "sound",
    feature = "enterprise",
))]
pub use aliases::*;
pub use core::{
    AnimatedOpen, ContentAlign, ContentSide, Controlled, FloatingOptions, FloatingPlacement,
    ImageLoadStatus, Orientation, Rect, aria_bool, clamp_point_to_viewport,
    compute_floating_position, copy_text_to_clipboard, data_flag, merge_attributes,
    roving_next_index, use_animated_open, use_controlled, use_effect_with_cleanup, use_floating,
    use_floating_point, use_focus_trap, use_global_escape_listener, use_global_keydown_listener,
    use_global_shortcut, use_id_or, use_outside_dismiss, use_outside_dismiss_when,
    use_outside_scroll_lock, use_unique_id,
};

#[cfg(feature = "forms")]
pub use crate::primitives::otp_input::OtpPattern;
#[cfg(feature = "enterprise")]
pub use primitives::attachment::AttachmentStatus;
#[cfg(feature = "media")]
pub use primitives::audio_player::{
    AudioPlayerContext, AudioTrack, EqPreset, RepeatMode, use_audio_player,
};
#[cfg(feature = "core")]
pub use primitives::badge::{BadgeSize, BadgeVariant};
#[cfg(feature = "enterprise")]
pub use primitives::bubble::{BubblePlacement, BubbleVariant};
#[cfg(feature = "core")]
pub use primitives::button::{ButtonSize, ButtonVariant};
#[cfg(feature = "core")]
pub use primitives::calendar::{CalendarDate, DateRange};
#[cfg(feature = "core")]
pub use primitives::card::CardVariant;
#[cfg(feature = "forms")]
pub use primitives::choice_cards::ChoiceCardOption;
#[cfg(feature = "core")]
pub use primitives::color_picker::HsvColor;
#[cfg(feature = "core")]
pub use primitives::combobox::default_combobox_filter;
#[cfg(feature = "enterprise")]
pub use primitives::command_palette::{CommandItem, filter_command_items};
#[cfg(feature = "enterprise")]
pub use primitives::confirm_dialog::ConfirmTone;
#[cfg(feature = "data")]
pub use primitives::copy_button::copy_to_clipboard;
#[cfg(feature = "data")]
pub use primitives::diff::compute_line_diff;
#[cfg(feature = "enterprise")]
pub use primitives::dock::DockLayoutState;
#[cfg(feature = "core")]
pub use primitives::drawer::DrawerSide;
#[cfg(feature = "forms")]
pub use primitives::file_dropzone::{DropzoneFile, DropzoneFileStatus};
#[cfg(feature = "enterprise")]
pub use primitives::filter_toolbar::FilterPillOption;
#[cfg(feature = "core")]
pub use primitives::grid_layout::GridItemRect;
#[cfg(feature = "media")]
pub use primitives::image::ImageStatus;
#[cfg(feature = "forms")]
pub use primitives::input::InputSize;
#[cfg(feature = "enterprise")]
pub use primitives::language_switcher::{LanguageOption, default_languages, filter_languages};
#[cfg(feature = "data")]
pub use primitives::list::matches_list_query;
#[cfg(feature = "data")]
pub use primitives::markdown::{
    InlineSpan, MarkdownBlock, MarkdownCalloutKind, TocItem, extract_toc, is_safe_markdown_url,
    parse_inline_spans, parse_markdown_blocks, slugify_heading,
};
#[cfg(feature = "core")]
pub use primitives::marker::MarkerVariant;
#[cfg(feature = "media")]
pub use primitives::media_lightbox::{LightboxItem, LightboxMediaKind};
#[cfg(feature = "enterprise")]
pub use primitives::message::{MessageRole, MessageStatus};
#[cfg(feature = "enterprise")]
pub use primitives::message_scroller::is_at_bottom;
#[cfg(feature = "enterprise")]
pub use primitives::mobile_bottom_nav::MobileNavItem;
#[cfg(feature = "enterprise")]
pub use primitives::notifications::{
    NotificationItem, NotificationKind, unread_notification_count,
};
#[cfg(feature = "enterprise")]
pub use primitives::page_header::{HeaderBreadcrumb, PageHeaderVariant};
#[cfg(feature = "forms")]
pub use primitives::password_input::evaluate_password_strength;
#[cfg(feature = "media")]
pub use primitives::pdf_viewer::{
    PdfFitMode, PdfViewMode, PdfViewerContext, sanitize_pdf_url, use_pdf_viewer,
};
#[cfg(feature = "core")]
pub use primitives::portal::{PortalId, use_portal};
#[cfg(feature = "enterprise")]
pub use primitives::pricing::{BillingPeriod, PricingTier};
#[cfg(feature = "data")]
pub use primitives::qr_code::{
    QrErrorCorrection, QrMatrix, QrPayload, QrShape, QrStatus, QrTimerStyle, encode_code128_bars,
    encode_qr_matrix, render_code128_svg,
};
#[cfg(feature = "forms")]
pub use primitives::questionnaire::toggle_answer;
#[cfg(feature = "core")]
pub use primitives::scroll_area::{ScrollDirection, ScrollType};
#[cfg(feature = "forms")]
pub use primitives::search_field::{FilterPosition, IconPosition, ScopeStyle};
#[cfg(feature = "enterprise")]
pub use primitives::sidebar_frame::{SidebarNavItem, SidebarNavSection, StudioOption};
#[cfg(feature = "sound")]
pub use primitives::sound::{
    SoundContext, SoundEvent, SoundProfile, SoundTuner, SoundWaveform, play_sound, try_use_sound,
    use_sound,
};
#[cfg(feature = "enterprise")]
pub use primitives::split_button::SplitButtonItem;
#[cfg(feature = "data")]
pub use primitives::stat_card::{StatTrend, sparkline_polyline_points};
#[cfg(feature = "enterprise")]
pub use primitives::switcher::{ScopeOption, filter_scopes};
#[cfg(feature = "enterprise")]
pub use primitives::table_pagination::pagination_bounds;
#[cfg(feature = "forms")]
pub use primitives::tag_input::can_add_tag;
#[cfg(feature = "core")]
pub use primitives::theme::{ThemeMode, use_theme};
#[cfg(feature = "core")]
pub use primitives::theme_toggle::ThemeToggleVariant;
#[cfg(feature = "forms")]
pub use primitives::time_field::{TimeSegmentKind, TimeValue};
#[cfg(feature = "data")]
pub use primitives::timeline::{TimelineItem, TimelineTone};
#[cfg(feature = "core")]
pub use primitives::toast::{
    ToastOptions, ToastPosition, ToastType, ToastUpdate, ToastVariant, Toasts, use_toast,
};
#[cfg(feature = "enterprise")]
pub use primitives::user_menu::{UserMenuItem, UserProfileInfo};
#[cfg(feature = "media")]
pub use primitives::video_player::{
    VideoChapter, VideoPlayerContext, VideoQuality, VideoSubtitleTrack, format_media_time,
    sanitize_media_url, use_video_player,
};
#[cfg(feature = "core")]
pub use primitives::virtual_list::virtual_range;
#[cfg(any(
    feature = "core",
    feature = "forms",
    feature = "data",
    feature = "media",
    feature = "sound",
    feature = "enterprise",
))]
pub use primitives::*;
