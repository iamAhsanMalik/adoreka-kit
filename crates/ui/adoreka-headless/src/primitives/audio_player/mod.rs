//! Headless accessible audio player state and controls (zero `document::eval`).

mod components;
mod context;

pub use components::{
    MuteTrigger, NextTrigger, PlayTrigger, PrevTrigger, RepeatTrigger, Root, RootProps, SeekBar,
    SeekBarProps, ShuffleTrigger, TriggerProps, VolumeSlider, VolumeSliderProps,
};
pub use context::{AudioPlayerContext, AudioTrack, EqPreset, RepeatMode, use_audio_player};
