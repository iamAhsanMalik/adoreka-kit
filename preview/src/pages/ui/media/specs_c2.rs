//! Static API specs for Media & Workspace (part 3b: Settings, `VideoPlayer`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const SETTINGS_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Settings",
    description: "Searchable preferences workspace with sidebar navigation, grouped setting rows, titles, descriptions, and right-aligned control slots.",
    badge: Some("Shell"),
    styled_code: r#"use adoreka_kit::ui::settings;
use dioxus::prelude::*;

#[component]
pub fn WorkspaceSettings() -> Element {
    rsx! {
        settings::Root {
            settings::Search {}
            settings::Sidebar { settings::NavItem { section_id: "general".to_owned(), "General" } }
            settings::Content {
                settings::Section { id: "general".to_owned(),
                    settings::Group {
                        settings::Item {
                            settings::ItemTitle { "Language" }
                            settings::ItemDescription { "Choose display locale." }
                        }
                    }
                }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::settings;
use dioxus::prelude::*;

#[component]
pub fn HeadlessSettings() -> Element {
    rsx! {
        settings::Root {
            settings::Sidebar { settings::NavItem { section_id: "gen".to_owned(), "General" } }
            settings::Content { settings::Section { id: "gen".to_owned(), "Settings" } }
        }
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::video_player;
use dioxus::prelude::*;

#[component]
pub fn DemoVideoPlayer() -> Element {
    rsx! {
        video_player::Root { duration: 120.0,
            video_player::Viewport {}
            video_player::PlayTrigger { "Play" }
            video_player::MuteTrigger { "Mute" }
            video_player::SeekBar {}
            video_player::VolumeSlider {}
            video_player::FullscreenTrigger { "Fullscreen" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::video_player;
use dioxus::prelude::*;

#[component]
pub fn HeadlessVideoPlayer() -> Element {
    rsx! { video_player::Root { duration: 120.0, video_player::Viewport {} video_player::PlayTrigger { "Play" } } }
}"#,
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
