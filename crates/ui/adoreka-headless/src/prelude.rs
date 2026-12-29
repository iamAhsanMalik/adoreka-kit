//! Common non-colliding imports for `adoreka-headless` consumers.

pub use crate::core::{
    ContentAlign, ContentSide, FloatingOptions, FloatingPlacement, ImageLoadStatus, Orientation,
    Rect, aria_bool, clamp_point_to_viewport, compute_floating_position, copy_text_to_clipboard,
    data_flag, merge_attributes, roving_next_index, use_animated_open, use_controlled,
    use_floating, use_floating_point, use_focus_trap, use_global_escape_listener,
    use_global_keydown_listener, use_global_shortcut, use_id_or, use_outside_dismiss,
    use_outside_dismiss_when, use_outside_scroll_lock, use_unique_id,
};
#[cfg(feature = "core")]
pub use crate::primitives::alert::AlertVariant;
#[cfg(feature = "enterprise")]
pub use crate::primitives::attachment::AttachmentStatus;
#[cfg(feature = "media")]
pub use crate::primitives::audio_player::{
    AudioPlayerContext, AudioTrack, EqPreset, RepeatMode, use_audio_player,
};
#[cfg(feature = "core")]
pub use crate::primitives::avatar::AvatarState;
#[cfg(feature = "core")]
pub use crate::primitives::badge::{BadgeSize, BadgeVariant};
#[cfg(feature = "enterprise")]
pub use crate::primitives::bubble::{BubblePlacement, BubbleVariant};
#[cfg(feature = "core")]
pub use crate::primitives::button::{ButtonSize, ButtonVariant};
#[cfg(feature = "core")]
pub use crate::primitives::calendar::{CalendarDate, DateRange};
#[cfg(feature = "core")]
pub use crate::primitives::card::CardVariant;
#[cfg(feature = "media")]
pub use crate::primitives::carousel::CarouselOrientation;
#[cfg(feature = "core")]
pub use crate::primitives::checkbox::CheckboxState;
#[cfg(feature = "forms")]
pub use crate::primitives::choice_cards::ChoiceCardOption;
#[cfg(feature = "core")]
pub use crate::primitives::color_picker::HsvColor;
#[cfg(feature = "core")]
pub use crate::primitives::combobox::default_combobox_filter;
#[cfg(feature = "enterprise")]
pub use crate::primitives::command_palette::{CommandItem, filter_command_items};
#[cfg(feature = "enterprise")]
pub use crate::primitives::confirm_dialog::ConfirmTone;
#[cfg(feature = "data")]
pub use crate::primitives::copy_button::copy_to_clipboard;
#[cfg(feature = "data")]
pub use crate::primitives::diff::{DiffLineKind, DiffMode, compute_line_diff};
#[cfg(feature = "enterprise")]
pub use crate::primitives::dock::DockLayoutState;
#[cfg(feature = "core")]
pub use crate::primitives::drawer::DrawerSide;
#[cfg(feature = "forms")]
pub use crate::primitives::file_dropzone::{DropzoneFile, DropzoneFileStatus};
#[cfg(feature = "enterprise")]
pub use crate::primitives::filter_toolbar::FilterPillOption;
#[cfg(feature = "core")]
pub use crate::primitives::grid_layout::GridItemRect;
#[cfg(feature = "media")]
pub use crate::primitives::image::ImageStatus;
#[cfg(feature = "forms")]
pub use crate::primitives::input::InputSize;
#[cfg(feature = "enterprise")]
pub use crate::primitives::language_switcher::{
    LanguageOption, default_languages, filter_languages,
};
#[cfg(feature = "data")]
pub use crate::primitives::list::matches_list_query;
#[cfg(feature = "data")]
pub use crate::primitives::markdown::{
    InlineSpan, MarkdownBlock, MarkdownCalloutKind, TocItem, extract_toc, is_safe_markdown_url,
    parse_inline_spans, parse_markdown_blocks, slugify_heading,
};
#[cfg(feature = "core")]
pub use crate::primitives::marker::MarkerVariant;
#[cfg(feature = "media")]
pub use crate::primitives::media_lightbox::{LightboxItem, LightboxMediaKind};
#[cfg(feature = "enterprise")]
pub use crate::primitives::message::{MessageRole, MessageStatus};
#[cfg(feature = "enterprise")]
pub use crate::primitives::message_scroller::is_at_bottom;
#[cfg(feature = "enterprise")]
pub use crate::primitives::mobile_bottom_nav::MobileNavItem;
#[cfg(feature = "enterprise")]
pub use crate::primitives::notifications::{
    NotificationItem, NotificationKind, unread_notification_count,
};
#[cfg(feature = "forms")]
pub use crate::primitives::otp_input::OtpPattern;
#[cfg(feature = "enterprise")]
pub use crate::primitives::page_header::{HeaderBreadcrumb, PageHeaderVariant};
#[cfg(feature = "core")]
pub use crate::primitives::pagination::{PaginationToken, pagination_pages};
#[cfg(feature = "forms")]
pub use crate::primitives::password_input::evaluate_password_strength;
#[cfg(feature = "media")]
pub use crate::primitives::pdf_viewer::{
    PdfFitMode, PdfViewMode, PdfViewerContext, sanitize_pdf_url, use_pdf_viewer,
};
#[cfg(feature = "core")]
pub use crate::primitives::portal::{PortalId, use_portal};
#[cfg(feature = "enterprise")]
pub use crate::primitives::pricing::{BillingPeriod, PricingTier};
#[cfg(feature = "data")]
pub use crate::primitives::qr_code::{
    QrErrorCorrection, QrMatrix, QrPayload, QrShape, QrStatus, QrTimerStyle, encode_code128_bars,
    encode_qr_matrix, render_code128_svg,
};
#[cfg(feature = "forms")]
pub use crate::primitives::questionnaire::toggle_answer;
#[cfg(feature = "core")]
pub use crate::primitives::scroll_area::{ScrollDirection, ScrollType};
#[cfg(feature = "forms")]
pub use crate::primitives::search_field::{FilterPosition, IconPosition, ScopeStyle};
#[cfg(feature = "enterprise")]
pub use crate::primitives::sidebar_frame::{SidebarNavItem, SidebarNavSection, StudioOption};
#[cfg(feature = "sound")]
pub use crate::primitives::sound::{
    SoundContext, SoundEvent, SoundProfile, SoundTuner, SoundWaveform, play_sound, try_use_sound,
    use_sound,
};
#[cfg(feature = "enterprise")]
pub use crate::primitives::split_button::SplitButtonItem;
#[cfg(feature = "data")]
pub use crate::primitives::stat_card::{StatTrend, sparkline_polyline_points};
#[cfg(feature = "enterprise")]
pub use crate::primitives::status_bar::StatusSectionAlign;
#[cfg(feature = "enterprise")]
pub use crate::primitives::stepper::{StepState, StepperOrientation};
#[cfg(feature = "enterprise")]
pub use crate::primitives::switcher::{ScopeOption, filter_scopes};
#[cfg(feature = "enterprise")]
pub use crate::primitives::table_pagination::pagination_bounds;
#[cfg(feature = "forms")]
pub use crate::primitives::tag_input::can_add_tag;
#[cfg(feature = "core")]
pub use crate::primitives::theme::{ThemeMode, use_theme};
#[cfg(feature = "core")]
pub use crate::primitives::theme_toggle::ThemeToggleVariant;
#[cfg(feature = "forms")]
pub use crate::primitives::time_field::{TimeSegmentKind, TimeValue};
#[cfg(feature = "data")]
pub use crate::primitives::timeline::{TimelineItem, TimelineTone};
#[cfg(feature = "core")]
pub use crate::primitives::toast::{
    ToastOptions, ToastPosition, ToastType, ToastUpdate, ToastVariant, Toasts, use_toast,
};
#[cfg(feature = "enterprise")]
pub use crate::primitives::user_menu::{UserMenuItem, UserProfileInfo};
#[cfg(feature = "media")]
pub use crate::primitives::video_player::{
    VideoChapter, VideoPlayerContext, VideoQuality, VideoSubtitleTrack, format_media_time,
    sanitize_media_url, use_video_player,
};
#[cfg(feature = "core")]
pub use crate::primitives::virtual_list::virtual_range;
#[cfg(any(
    feature = "core",
    feature = "forms",
    feature = "data",
    feature = "media",
    feature = "sound",
    feature = "enterprise",
))]
pub use crate::primitives::*;
