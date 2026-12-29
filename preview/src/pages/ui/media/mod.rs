//! Dedicated per-component documentation pages for all 13 Media & Workspace primitives.

mod demos_a;
mod demos_b;
mod demos_media;
mod specs_a;
mod specs_a2;
mod specs_b;
mod specs_b2;
mod specs_c;
mod specs_c2;

use super::doc_shell::UiComponentEntry;

/// Registry entries for all 13 Media & Workspace primitives in `adoreka-headless`.
pub const MEDIA_ENTRIES: &[UiComponentEntry] = &[
    UiComponentEntry {
        id: "ui-attachment",
        hash: "/ui/attachment",
        label: "Attachment",
        group: "Media & Workspace",
        badge: Some("4 states"),
        summary: "File attachment list supporting Pending, Uploading, Ready, and Error states.",
        spec: &specs_a::ATTACHMENT_SPEC,
        render: demos_a::render_attachment,
    },
    UiComponentEntry {
        id: "ui-audio-player",
        hash: "/ui/audio-player",
        label: "Audio Player",
        group: "Media & Workspace",
        badge: Some("Media"),
        summary: "Accessible audio playlist controller with play, mute, shuffle, repeat, and seek.",
        spec: &specs_a::AUDIO_PLAYER_SPEC,
        render: demos_a::render_audio_player,
    },
    UiComponentEntry {
        id: "ui-bubble",
        hash: "/ui/bubble",
        label: "Bubble",
        group: "Media & Workspace",
        badge: Some("3 vars"),
        summary: "Chat message bubbles with Start/End placement, 3 variants, and typing indicator.",
        spec: &specs_a2::BUBBLE_SPEC,
        render: demos_a::render_bubble,
    },
    UiComponentEntry {
        id: "ui-carousel",
        hash: "/ui/carousel",
        label: "Carousel",
        group: "Media & Workspace",
        badge: Some("2 axes"),
        summary: "Looping slide carousel supporting Horizontal and Vertical orientations and indicators.",
        spec: &specs_a2::CAROUSEL_SPEC,
        render: demos_a::render_carousel,
    },
    UiComponentEntry {
        id: "ui-editor",
        hash: "/ui/editor",
        label: "Editor",
        group: "Media & Workspace",
        badge: Some("Input"),
        summary: "Multi-line code/text editor frame with toolbar, line gutter, input, and status bar.",
        spec: &specs_b::EDITOR_SPEC,
        render: demos_a::render_editor,
    },
    UiComponentEntry {
        id: "ui-image",
        hash: "/ui/image",
        label: "Image",
        group: "Media & Workspace",
        badge: Some("States"),
        summary: "Responsive image wrapper tracking Loading, Loaded, and Error fallback states.",
        spec: &specs_b::IMAGE_SPEC,
        render: demos_a::render_image,
    },
    UiComponentEntry {
        id: "ui-message",
        hash: "/ui/message",
        label: "Message",
        group: "Media & Workspace",
        badge: Some("3 roles"),
        summary: "Semantic <article> message card for User, Assistant, and System roles & statuses.",
        spec: &specs_b2::MESSAGE_SPEC,
        render: demos_a::render_message,
    },
    UiComponentEntry {
        id: "ui-message-scroller",
        hash: "/ui/message-scroller",
        label: "Message Scroller",
        group: "Media & Workspace",
        badge: Some("Chat"),
        summary: "Scrollable conversation viewport with accessible Jump-to-Bottom trigger.",
        spec: &specs_b2::MESSAGE_SCROLLER_SPEC,
        render: demos_b::render_message_scroller,
    },
    UiComponentEntry {
        id: "ui-pdf-viewer",
        hash: "/ui/pdf-viewer",
        label: "PDF Viewer",
        group: "Media & Workspace",
        badge: Some("Docs"),
        summary: "Headless PDF viewer state & toolbar with page, zoom, rotate, and fit/view modes.",
        spec: &specs_b2::PDF_VIEWER_SPEC,
        render: demos_media::render_pdf_viewer,
    },
    UiComponentEntry {
        id: "ui-qr-code",
        hash: "/ui/qr-code",
        label: "QR Code",
        group: "Media & Workspace",
        badge: Some("SVG"),
        summary: "Pure-Rust SVG QR matrix, Code128 barcode, TOTP timer, and payload formatters.",
        spec: &specs_c::QR_CODE_SPEC,
        render: demos_media::render_qr_code,
    },
    UiComponentEntry {
        id: "ui-questionnaire",
        hash: "/ui/questionnaire",
        label: "Questionnaire",
        group: "Media & Workspace",
        badge: Some("Steps"),
        summary: "Multi-step survey form with single/multi choice questions and progress bar.",
        spec: &specs_c::QUESTIONNAIRE_SPEC,
        render: demos_b::render_questionnaire,
    },
    UiComponentEntry {
        id: "ui-settings",
        hash: "/ui/settings",
        label: "Settings",
        group: "Media & Workspace",
        badge: Some("Shell"),
        summary: "Searchable settings workspace with sidebar navigation, groups, and item controls.",
        spec: &specs_c2::SETTINGS_SPEC,
        render: demos_b::render_settings,
    },
    UiComponentEntry {
        id: "ui-video-player",
        hash: "/ui/video-player",
        label: "Video Player",
        group: "Media & Workspace",
        badge: Some("Media"),
        summary: "Accessible video player shell with play, mute, rate, PiP, fullscreen, and seek.",
        spec: &specs_c2::VIDEO_PLAYER_SPEC,
        render: demos_media::render_video_player,
    },
];
