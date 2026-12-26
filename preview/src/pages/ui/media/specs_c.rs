//! Static API specs for Media & Workspace (part 3: remaining 4 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const QR_CODE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "QR Code",
    description: "Pure-Rust SVG QR matrix generator with 4 error-correction levels, 3 module shapes (`Square`, `Rounded`, `Dots`), 4 status overlays, TOTP timer, secret key, and Code128 barcode.",
    badge: Some("SVG"),
    styled_code: "use adoreka_kit::ui::qr_code::{self, QrErrorCorrection, QrShape};\nrsx! { qr_code::Root { value: \"https://example.com\".into(), level: QrErrorCorrection::Medium, shape: QrShape::Dots, qr_code::Frame {} } }",
    headless_code: "// Pure RSX <svg> output with zero JS or raw HTML.",
    anatomy: "Root { value, level, shape, status, Frame { StatusOverlay {} } Caption {} Timer {} SecretKey {} Barcode {} Actions {} }",
    parts: &[
        PartRow { name: "qr_code::Frame", role: "img", desc: "Pure RSX SVG QR matrix." },
        PartRow { name: "qr_code::Barcode", role: "img", desc: "Pure RSX SVG Code128 strip." },
        PartRow { name: "qr_code::Timer", role: "timer", desc: "Countdown bar or ring indicator." },
    ],
    props: &[
        PropRow {
            name: "value",
            ty: "String",
            default: "required",
            desc: "Encoded QR payload text.",
        },
        PropRow {
            name: "remaining_secs",
            ty: "u32",
            default: "required",
            desc: "Seconds remaining on Timer.",
        },
    ],
    variants_info: &[
        PropRow {
            name: "QrErrorCorrection",
            ty: "enum",
            default: "Medium",
            desc: "Low | Medium | Quartile | High",
        },
        PropRow { name: "QrShape", ty: "enum", default: "Square", desc: "Square | Rounded | Dots" },
        PropRow {
            name: "QrStatus",
            ty: "enum",
            default: "Active",
            desc: "Active | Loading | Expired | Scanned",
        },
        PropRow { name: "QrTimerStyle", ty: "enum", default: "Bar", desc: "Bar | Ring" },
    ],
    data_attrs: &[
        DataAttrRow {
            attr: "data-shape",
            values: "square | rounded | dots",
            target: "qr-code",
            desc: "Module corner radius.",
        },
        DataAttrRow {
            attr: "data-status",
            values: "active | loading | expired | scanned",
            target: "qr-code",
            desc: "Lifecycle status.",
        },
    ],
    keys: &[],
    a11y_notes: "SVG frames emit role=\"img\" with descriptive aria-label; status overlays use role=\"status\".",
};

pub const QUESTIONNAIRE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Questionnaire",
    description: "Multi-step survey `<form>` supporting controlled steps, single- and multi-choice questions, progress indicator, and Back/Next/Submit navigation.",
    badge: Some("Steps"),
    styled_code: "use adoreka_kit::ui::questionnaire as q;\nrsx! { q::Root { total_steps: 2, q::Step { index: 0, q::Question { q::Option { value: \"a\".into(), \"A\" } } } } }",
    headless_code: "// Pure Rust toggle_answer helper + form semantics.",
    anatomy: "Root { Header { Title {} Description {} Progress {} } Step { index, Question { Option {} } } Navigation { Prev {} Next {} Submit {} } }",
    parts: &[
        PartRow { name: "questionnaire::Root", role: "form", desc: "Step state coordinator." },
        PartRow {
            name: "questionnaire::Progress",
            role: "progressbar",
            desc: "Current step progress indicator.",
        },
    ],
    props: &[
        PropRow { name: "total_steps", ty: "usize", default: "1", desc: "Total survey steps." },
        PropRow {
            name: "multiple",
            ty: "bool",
            default: "false",
            desc: "Enables multi-select question mode.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "questionnaire-*",
        target: "slots",
        desc: "Form layout hooks.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "Option",
        behavior: "Selects option or submits current step.",
    }],
    a11y_notes: "Pass aria_label via GlobalAttributes on questionnaire::Progress.",
};

pub const SETTINGS_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Settings",
    description: "Searchable preferences workspace with sidebar navigation, grouped setting rows, titles, descriptions, and right-aligned control slots.",
    badge: Some("Shell"),
    styled_code: "use adoreka_kit::ui::settings;\nrsx! { settings::Root { settings::Search {} settings::Sidebar { settings::NavItem { section_id: \"gen\".into(), \"General\" } } settings::Content { /* Section */ } } }",
    headless_code: "// Controlled or uncontrolled active section id.",
    anatomy: "Root { Search {} Sidebar { NavItem {} } Content { Section { Group { Item { ItemTitle {} ItemDescription {} ItemControl {} } } } } }",
    parts: &[
        PartRow { name: "settings::Sidebar", role: "nav", desc: "Section switcher sidebar." },
        PartRow {
            name: "settings::Item",
            role: "div",
            desc: "Title, description, and control row.",
        },
    ],
    props: &[PropRow {
        name: "section / default_section",
        ty: "String",
        default: "first",
        desc: "Active section identifier.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "settings-*",
        target: "slots",
        desc: "Workspace layout hooks.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "NavItem",
        behavior: "Activates sidebar navigation items.",
    }],
    a11y_notes: "Pairs every setting control with clear ItemTitle and ItemDescription copy.",
};

pub const VIDEO_PLAYER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Video Player",
    description: "Headless video player region with sanitized URLs, play/pause, mute, playback rate cycle, Picture-in-Picture, fullscreen toggle, seek bar, volume slider, and time display.",
    badge: Some("Media"),
    styled_code: "use adoreka_kit::ui::video_player;\nrsx! { video_player::Root { duration: 120.0, video_player::Viewport {} video_player::PlayTrigger { \"Play\" } video_player::SeekBar {} } }",
    headless_code: "// Zero document::eval; URLs validated by sanitize_media_url.",
    anatomy: "Root { Viewport { src?, poster? } PlayTrigger {} MuteTrigger {} PlaybackRateTrigger {} PipTrigger {} FullscreenTrigger {} TimeDisplay {} SeekBar {} VolumeSlider {} }",
    parts: &[
        PartRow {
            name: "video_player::Root",
            role: "region",
            desc: "Provides VideoPlayerContext.",
        },
        PartRow {
            name: "video_player::Viewport",
            role: "video",
            desc: "Native HTML <video> element.",
        },
        PartRow {
            name: "SeekBar / VolumeSlider",
            role: "slider",
            desc: "Keyboard-accessible range controls.",
        },
    ],
    props: &[
        PropRow {
            name: "duration",
            ty: "f64",
            default: "0.0",
            desc: "Known media duration in seconds.",
        },
        PropRow {
            name: "src / poster",
            ty: "Option<String>",
            default: "None",
            desc: "Sanitized media URLs.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-playing",
        values: "true | false",
        target: "video-player",
        desc: "Playback state token.",
    }],
    keys: &[KeyRow {
        key: "ArrowLeft / ArrowRight",
        scope: "Slider",
        behavior: "Adjust SeekBar or VolumeSlider.",
    }],
    a11y_notes: "Every transport control button carries an explicit aria-label and toggle state.",
};
