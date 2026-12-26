//! Static API specs for Media & Workspace (part 1: first 4 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const ATTACHMENT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Attachment",
    description: "Accessible file attachment list (`role=\"list\"`) exposing 4 upload lifecycle states (`Pending`, `Uploading`, `Ready`, `Error`), progress bar, and remove button.",
    badge: Some("4 states"),
    styled_code: "use adoreka_kit::ui::attachment::{self, AttachmentStatus};\nrsx! { attachment::List { attachment::Item { status: AttachmentStatus::Uploading, attachment::Name { \"file.pdf\" } attachment::Progress { value: 68.0 } } } }",
    headless_code: "// Emits role=\"list\" / role=\"listitem\" / role=\"progressbar\".",
    anatomy: "List { Item { status, Preview {} Name {} Meta {} Progress { value } Remove {} } }",
    parts: &[
        PartRow {
            name: "List / Item",
            role: "list / listitem",
            desc: "Attachment collection and row.",
        },
        PartRow {
            name: "Progress",
            role: "progressbar",
            desc: "Clamped 0..=100 upload percentage.",
        },
        PartRow { name: "Remove", role: "button", desc: "Native button with on_remove callback." },
    ],
    props: &[
        PropRow {
            name: "status",
            ty: "AttachmentStatus",
            default: "Pending",
            desc: "Upload lifecycle state.",
        },
        PropRow {
            name: "value",
            ty: "f64",
            default: "required",
            desc: "Progress percentage (0..=100).",
        },
    ],
    variants_info: &[PropRow {
        name: "AttachmentStatus",
        ty: "enum",
        default: "Pending",
        desc: "Pending | Uploading | Ready | Error",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-status",
        values: "pending | uploading | ready | error",
        target: "attachment-item",
        desc: "Upload state styling hook.",
    }],
    keys: &[KeyRow { key: "Enter / Space", scope: "Remove", behavior: "Activates Remove button." }],
    a11y_notes: "Pass aria_label via GlobalAttributes on attachment::Progress to label each progressbar.",
};

pub const AUDIO_PLAYER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Audio Player",
    description: "Reactive headless audio player controller with playlist tracks, play/pause, mute, shuffle, repeat modes (`Off`, `All`, `One`), EQ presets, seek bar, and volume slider.",
    badge: Some("Media"),
    styled_code: "use adoreka_kit::ui::audio_player::{self, AudioTrack};\nrsx! { audio_player::Root { tracks, audio_player::PlayTrigger { \"Play\" } audio_player::SeekBar {} } }",
    headless_code: "// Zero document::eval; pure reactive Dioxus signals.",
    anatomy: "Root { tracks, PrevTrigger {} PlayTrigger {} NextTrigger {} ShuffleTrigger {} RepeatTrigger {} MuteTrigger {} SeekBar {} VolumeSlider {} }",
    parts: &[
        PartRow { name: "Root", role: "region", desc: "Provides AudioPlayerContext." },
        PartRow {
            name: "SeekBar / VolumeSlider",
            role: "slider",
            desc: "Keyboard-adjustable range controls.",
        },
        PartRow { name: "*Trigger", role: "button", desc: "Toggle/action transport controls." },
    ],
    props: &[PropRow {
        name: "tracks",
        ty: "Vec<AudioTrack>",
        default: "[]",
        desc: "Initial playlist items.",
    }],
    variants_info: &[
        PropRow { name: "RepeatMode", ty: "enum", default: "Off", desc: "Off | All | One" },
        PropRow {
            name: "EqPreset",
            ty: "enum",
            default: "Flat",
            desc: "Flat | Bass | Vocal | Studio",
        },
    ],
    data_attrs: &[
        DataAttrRow {
            attr: "data-playing",
            values: "true | false",
            target: "audio-player",
            desc: "Playback state.",
        },
        DataAttrRow {
            attr: "data-repeat",
            values: "off | all | one",
            target: "audio-repeat",
            desc: "Repeat cycle token.",
        },
    ],
    keys: &[KeyRow {
        key: "ArrowLeft / ArrowRight",
        scope: "Slider",
        behavior: "Adjust SeekBar or VolumeSlider.",
    }],
    a11y_notes: "All transport triggers emit descriptive aria-label and aria-pressed state.",
};

pub const BUBBLE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Bubble",
    description: "Chat message bubble supporting `Start`/`End` placement, 3 visual variants (`Default`, `Filled`, `Outline`), avatar, header, footer, and typing indicator.",
    badge: Some("3 vars"),
    styled_code: "use adoreka_kit::ui::bubble::{self, BubblePlacement, BubbleVariant};\nrsx! { bubble::Root { placement: BubblePlacement::End, variant: BubbleVariant::Filled, bubble::Content { \"Hello\" } } }",
    headless_code: "// Pure semantic chat bubble slots.",
    anatomy: "Root { placement, variant, Avatar {} Header {} Content {} Footer {} Typing {} }",
    parts: &[
        PartRow { name: "bubble::Root", role: "div", desc: "Alignment and variant wrapper." },
        PartRow { name: "Typing", role: "status", desc: "Live typing indicator label." },
    ],
    props: &[
        PropRow {
            name: "placement",
            ty: "BubblePlacement",
            default: "Start",
            desc: "Inline start or end alignment.",
        },
        PropRow {
            name: "variant",
            ty: "BubbleVariant",
            default: "Default",
            desc: "Visual emphasis surface.",
        },
    ],
    variants_info: &[
        PropRow { name: "BubblePlacement", ty: "enum", default: "Start", desc: "Start | End" },
        PropRow {
            name: "BubbleVariant",
            ty: "enum",
            default: "Default",
            desc: "Default | Filled | Outline",
        },
    ],
    data_attrs: &[
        DataAttrRow {
            attr: "data-placement",
            values: "start | end",
            target: "bubble",
            desc: "Horizontal alignment.",
        },
        DataAttrRow {
            attr: "data-variant",
            values: "default | filled | outline",
            target: "bubble",
            desc: "Surface emphasis.",
        },
    ],
    keys: &[],
    a11y_notes: "Typing slot exposes live status text for screen readers.",
};

pub const CAROUSEL_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Carousel",
    description: "Looping slide carousel supporting `Horizontal` and `Vertical` orientations, previous/next controls, and clickable slide indicators.",
    badge: Some("2 axes"),
    styled_code: "use adoreka_kit::ui::carousel::{self, CarouselOrientation};\nrsx! { carousel::Root { loop_slides: true, orientation: CarouselOrientation::Horizontal, /* Viewport & Track */ } }",
    headless_code: "// Controlled or uncontrolled active slide index.",
    anatomy: "Root { Viewport { Track { Slide { index } } } Previous {} Indicators { Indicator { index } } Next {} }",
    parts: &[
        PartRow {
            name: "carousel::Root",
            role: "region",
            desc: "Carousel coordinator with aria-label.",
        },
        PartRow {
            name: "Previous / Next / Indicator",
            role: "button",
            desc: "Slide navigation controls.",
        },
    ],
    props: &[
        PropRow {
            name: "loop_slides",
            ty: "bool",
            default: "false",
            desc: "Wraps around at ends.",
        },
        PropRow {
            name: "orientation",
            ty: "CarouselOrientation",
            default: "Horizontal",
            desc: "Scroll/navigation axis.",
        },
    ],
    variants_info: &[PropRow {
        name: "CarouselOrientation",
        ty: "enum",
        default: "Horizontal",
        desc: "Horizontal | Vertical",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-orientation",
        values: "horizontal | vertical",
        target: "carousel",
        desc: "Layout axis.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "Control",
        behavior: "Activates slide controls and indicators.",
    }],
    a11y_notes: "Provides explicit labels on slide indicators and never auto-advances without user consent (WCAG 2.2.2).",
};
