//! Headless accessible video player state and controls (zero `document::eval`).

mod components;
mod context;
mod sync;

pub use components::{
    FullscreenTrigger, MuteTrigger, PipTrigger, PlayTrigger, PlaybackRateTrigger, Root, RootProps,
    SeekBar, SeekBarProps, TimeDisplay, TimeDisplayProps, TriggerProps, Viewport, ViewportProps,
    VolumeSlider, VolumeSliderProps,
};
pub use context::{
    VideoChapter, VideoPlayerContext, VideoQuality, VideoSubtitleTrack, format_media_time,
    sanitize_media_url, use_video_player,
};
