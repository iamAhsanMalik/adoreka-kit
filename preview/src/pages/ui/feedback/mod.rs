//! Dedicated per-component documentation pages for all 11 Feedback & Status primitives.

mod demos;
mod specs_a;
mod specs_a2;
mod specs_b;
mod specs_b2;

use super::doc_shell::UiComponentEntry;

/// Registry entries for all 11 Feedback & Status primitives in `adoreka-headless`.
pub const FEEDBACK_ENTRIES: &[UiComponentEntry] = &[
    UiComponentEntry {
        id: "ui-alert",
        hash: "/ui/alert",
        label: "Alert",
        group: "Feedback & Status",
        badge: Some("5 vars"),
        summary: "Semantic alert banner with Default, Destructive, Warning, Success, and Info tones.",
        spec: &specs_a::ALERT_SPEC,
        render: demos::render_alert,
    },
    UiComponentEntry {
        id: "ui-empty-state",
        hash: "/ui/empty-state",
        label: "Empty State",
        group: "Feedback & Status",
        badge: Some("Status"),
        summary: "Centered zero-data status region with icon, title, description, CTA, and compact mode.",
        spec: &specs_a::EMPTY_STATE_SPEC,
        render: demos::render_empty_state,
    },
    UiComponentEntry {
        id: "ui-loading-state",
        hash: "/ui/loading-state",
        label: "Loading & Skeleton",
        group: "Feedback & Status",
        badge: Some("Busy"),
        summary: "Polite aria-busy LoadingState indicator paired with decorative Skeleton placeholders.",
        spec: &specs_a::LOADING_STATE_SPEC,
        render: demos::render_loading_state,
    },
    UiComponentEntry {
        id: "ui-meter",
        hash: "/ui/meter",
        label: "Meter",
        group: "Feedback & Status",
        badge: Some("Scalar"),
        summary: "Accessible scalar measurement bar exposing role=\"meter\" and percentage readout.",
        spec: &specs_a2::METER_SPEC,
        render: demos::render_meter,
    },
    UiComponentEntry {
        id: "ui-notifications",
        hash: "/ui/notifications",
        label: "Notifications",
        group: "Feedback & Status",
        badge: Some("4 kinds"),
        summary: "Bell popover with unread counter, Info/Success/Warning/Error kinds, and mark-all-read.",
        spec: &specs_a2::NOTIFICATIONS_SPEC,
        render: demos::render_notifications,
    },
    UiComponentEntry {
        id: "ui-progress",
        hash: "/ui/progress",
        label: "Progress",
        group: "Feedback & Status",
        badge: Some("Det/Indet"),
        summary: "Determinate, complete, and indeterminate progress bar primitives.",
        spec: &specs_a2::PROGRESS_SPEC,
        render: demos::render_progress,
    },
    UiComponentEntry {
        id: "ui-sound",
        hash: "/ui/sound",
        label: "Sound Feedback",
        group: "Feedback & Status",
        badge: Some("Audio"),
        summary: "Zero-eval sound cue context with Subtle/Crisp/Muted profiles and mute toggle.",
        spec: &specs_b::SOUND_SPEC,
        render: demos::render_sound,
    },
    UiComponentEntry {
        id: "ui-spinner",
        hash: "/ui/spinner",
        label: "Spinner",
        group: "Feedback & Status",
        badge: Some("Status"),
        summary: "Indeterminate loading spinner honoring prefers-reduced-motion.",
        spec: &specs_b::SPINNER_SPEC,
        render: demos::render_spinner,
    },
    UiComponentEntry {
        id: "ui-theme",
        hash: "/ui/theme",
        label: "Theme Provider",
        group: "Feedback & Status",
        badge: Some("3 modes"),
        summary: "Headless Light, Dark, and System theme state provider and toggle primitive.",
        spec: &specs_b::THEME_SPEC,
        render: demos::render_theme,
    },
    UiComponentEntry {
        id: "ui-theme-toggle",
        hash: "/ui/theme-toggle",
        label: "Theme Toggle",
        group: "Feedback & Status",
        badge: Some("3 vars"),
        summary: "Color-scheme switcher supporting Icon, Pill, and Segmented layout variants.",
        spec: &specs_b2::THEME_TOGGLE_SPEC,
        render: demos::render_theme_toggle,
    },
    UiComponentEntry {
        id: "ui-toast",
        hash: "/ui/toast",
        label: "Toast",
        group: "Feedback & Status",
        badge: Some("5 types"),
        summary: "Live-region toast queue supporting 5 severities, 3 variants, and 6 corner positions.",
        spec: &specs_b2::TOAST_SPEC,
        render: demos::render_toast,
    },
];
