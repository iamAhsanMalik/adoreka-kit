//! Headless accessible audio player state and controls (zero `document::eval`).

mod components;
mod context;
mod controls;

pub use components::{
    MuteTrigger, NextTrigger, PlayTrigger, PrevTrigger, RepeatTrigger, Root, RootProps,
    ShuffleTrigger, TriggerProps,
};
pub use context::{
    AudioPlayerContext, AudioTrack, EqPreset, RepeatMode, ended_next_track, next_track_index,
    prev_track_index, use_audio_player,
};
pub use controls::{SeekBar, SeekBarProps, VolumeSlider, VolumeSliderProps};
