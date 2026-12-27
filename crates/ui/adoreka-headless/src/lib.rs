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

pub use primitives::{
    accordion, alert, alert_dialog, app_shell, aspect_ratio, attachment, audio_player, avatar,
    breadcrumb, bubble, calendar, carousel, checkbox, choice_cards, code_block, collapsible,
    color_picker, combobox, command, command_palette, confirm_dialog, context_menu, copy_button,
    date_picker, description_list, dialog, diff, dock, drag_and_drop_list, drawer, dropdown_menu,
    editor, empty_state, field, fieldset, file_dropzone, filter_toolbar, form_field, grid_layout,
    hover_card, image, kbd, label, language_switcher, list, listbox, loading_state, markdown,
    marker, media_lightbox, menubar, message, message_scroller, meter, mobile_bottom_nav, navbar,
    notifications, number_field, otp_input, page_header, pagination, password_input, pdf_viewer,
    popover, portal, pricing, progress, qr_code, questionnaire, radio_group, rating, resizable,
    scroll_area, search_field, select, separator, settings, sidebar_frame, slider, sound, spinner,
    split_button, stat_card, status_bar, stepper, switch, switcher, table_pagination, tabs,
    tag_group, tag_input, text_view, theme, theme_toggle, time_field, timeline, toast, toggle,
    toggle_group, toolbar, tooltip, topbar_frame, tree_view, user_menu, video_player, virtual_list,
};

pub use primitives::attachment::AttachmentStatus;
pub use primitives::audio_player::{
    AudioPlayerContext, AudioTrack, EqPreset, RepeatMode, use_audio_player,
};
pub use primitives::bubble::{BubblePlacement, BubbleVariant};
pub use primitives::calendar::{CalendarDate, DateRange};
pub use primitives::choice_cards::ChoiceCardOption;
pub use primitives::color_picker::HsvColor;
pub use primitives::combobox::default_combobox_filter;
pub use primitives::command_palette::{CommandItem, filter_command_items};
pub use primitives::confirm_dialog::ConfirmTone;
pub use primitives::copy_button::copy_to_clipboard;
pub use primitives::diff::compute_line_diff;
pub use primitives::dock::DockLayoutState;
pub use primitives::drawer::DrawerSide;
pub use primitives::file_dropzone::{DropzoneFile, DropzoneFileStatus};
pub use primitives::filter_toolbar::FilterPillOption;
pub use primitives::grid_layout::GridItemRect;
pub use primitives::image::ImageStatus;
pub use primitives::language_switcher::{LanguageOption, default_languages, filter_languages};
pub use primitives::list::matches_list_query;
pub use primitives::markdown::{
    InlineSpan, MarkdownBlock, MarkdownCalloutKind, TocItem, extract_toc, is_safe_markdown_url,
    parse_inline_spans, parse_markdown_blocks, slugify_heading,
};
pub use primitives::marker::MarkerVariant;
pub use primitives::media_lightbox::{LightboxItem, LightboxMediaKind};
pub use primitives::message::{MessageRole, MessageStatus};
pub use primitives::message_scroller::is_at_bottom;
pub use primitives::mobile_bottom_nav::MobileNavItem;
pub use primitives::notifications::{
    NotificationItem, NotificationKind, unread_notification_count,
};
pub use primitives::otp_input::OtpPattern;
pub use primitives::page_header::{HeaderBreadcrumb, PageHeaderVariant};
pub use primitives::password_input::evaluate_password_strength;
pub use primitives::pdf_viewer::{
    PdfFitMode, PdfViewMode, PdfViewerContext, sanitize_pdf_url, use_pdf_viewer,
};
pub use primitives::portal::{PortalId, use_portal};
pub use primitives::pricing::{BillingPeriod, PricingTier};
pub use primitives::qr_code::{
    QrErrorCorrection, QrMatrix, QrPayload, QrShape, QrStatus, QrTimerStyle, encode_code128_bars,
    encode_qr_matrix, render_code128_svg,
};
pub use primitives::questionnaire::toggle_answer;
pub use primitives::scroll_area::{ScrollDirection, ScrollType};
pub use primitives::search_field::{FilterPosition, IconPosition, ScopeStyle};
pub use primitives::sidebar_frame::{SidebarNavItem, SidebarNavSection};
pub use primitives::sound::{
    SoundContext, SoundEvent, SoundProfile, SoundTuner, SoundWaveform, play_sound, try_use_sound,
    use_sound,
};
pub use primitives::split_button::SplitButtonItem;
pub use primitives::stat_card::{StatTrend, sparkline_polyline_points};
pub use primitives::switcher::{ScopeOption, filter_scopes};
pub use primitives::table_pagination::pagination_bounds;
pub use primitives::tag_input::can_add_tag;
pub use primitives::theme::{ThemeMode, use_theme};
pub use primitives::theme_toggle::ThemeToggleVariant;
pub use primitives::time_field::{TimeSegmentKind, TimeValue};
pub use primitives::timeline::{TimelineItem, TimelineTone};
pub use primitives::toast::{
    ToastOptions, ToastPosition, ToastType, ToastUpdate, ToastVariant, Toasts, use_toast,
};
pub use primitives::user_menu::{UserMenuItem, UserProfileInfo};
pub use primitives::video_player::{
    VideoChapter, VideoPlayerContext, VideoQuality, VideoSubtitleTrack, format_media_time,
    sanitize_media_url, use_video_player,
};
pub use primitives::virtual_list::virtual_range;
