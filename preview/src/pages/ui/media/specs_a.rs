//! Static API specs for Media & Workspace (part 1: first 4 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const ATTACHMENT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Attachment",
    description: "Accessible file attachment list (role=\"list\") exposing 4 upload lifecycle states (Pending, Uploading, Ready, Error), progress bar, and remove button.",
    badge: Some("4 states"),
    styled_code: r#"use adoreka_kit::ui::attachment::{self, AttachmentStatus};
use dioxus::prelude::*;

#[component]
pub fn UploadAttachments() -> Element {
    rsx! {
        attachment::List {
            attachment::Item { status: AttachmentStatus::Uploading,
                attachment::Name { "report.pdf" }
                attachment::Meta { "1.8 MB · 68%" }
                attachment::Progress { value: 68.0 }
                attachment::Remove { aria_label: "Remove report.pdf", "×" }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::attachment::{self, AttachmentStatus};
use dioxus::prelude::*;

#[component]
pub fn HeadlessAttachment() -> Element {
    rsx! {
        attachment::List {
            attachment::Item { status: AttachmentStatus::Ready, attachment::Name { "file.pdf" } }
        }
    }
}"#,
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
    description: "Reactive headless audio player controller with playlist tracks, play/pause, mute, shuffle, repeat modes (Off, All, One), EQ presets, seek bar, and volume slider.",
    badge: Some("Media"),
    styled_code: r#"use adoreka_kit::ui::audio_player::{self, AudioTrack};
use dioxus::prelude::*;

#[component]
pub fn PodcastPlayer() -> Element {
    let tracks = vec![AudioTrack::new("1", "Intro Episode", "/audio/intro.mp3").duration(185.0)];
    rsx! {
        audio_player::Root { tracks,
            audio_player::PrevTrigger { "Prev" }
            audio_player::PlayTrigger { "Play" }
            audio_player::NextTrigger { "Next" }
            audio_player::SeekBar {}
            audio_player::VolumeSlider {}
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::audio_player::{self, AudioTrack};
use dioxus::prelude::*;

#[component]
pub fn HeadlessAudioPlayer() -> Element {
    let tracks = vec![AudioTrack::new("1", "Track 1", "/audio/track.mp3")];
    rsx! { audio_player::Root { tracks, audio_player::PlayTrigger { "Play" } audio_player::SeekBar {} } }
}"#,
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
