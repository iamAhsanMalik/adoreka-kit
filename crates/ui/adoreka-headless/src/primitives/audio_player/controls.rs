//! Interactive seek bar and volume slider controls for `audio_player`.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::use_audio_player;
use crate::core::{dom, use_unique_id};

fn pointer_ratio(id: &str, client_x: f64) -> Option<f64> {
    let (left, _top, width, _height) = dom::get_element_rect(id)?;
    if !width.is_finite() || width <= 0.0 || !client_x.is_finite() {
        return None;
    }
    Some(((client_x - left) / width).clamp(0.0, 1.0))
}

/// Props for [`SeekBar`].
#[derive(Props, Clone, PartialEq)]
pub struct SeekBarProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional progress track / thumb children.
    #[props(default)]
    pub children: Element,
}

/// Keyboard- and pointer-accessible playback seek slider (`role="slider"`).
#[component]
pub fn SeekBar(props: SeekBarProps) -> Element {
    let mut ctx = use_audio_player();
    let slider_id = use_unique_id();
    let mut dragging = use_signal(|| false);
    let max_f = ctx.effective_duration();
    let max = max_f.round() as u64;
    let cur = (*ctx.current_time.read()).round() as u64;
    let sid = slider_id.read().clone();
    let mut apply_seek = move |client_x: f64| {
        if let Some(ratio) = pointer_ratio(&slider_id.peek(), client_x) {
            ctx.seek(ratio * max_f);
        }
    };
    rsx! {
        button {
            id: "{sid}",
            r#type: "button",
            role: "slider",
            aria_label: "Seek",
            aria_valuemin: "0",
            aria_valuemax: "{max}",
            aria_valuenow: "{cur}",
            "data-slot": "audio-seek",
            onpointerdown: move |evt: PointerEvent| {
                dragging.set(true);
                dom::set_pointer_capture(&slider_id.peek(), evt.data().pointer_id());
                apply_seek(evt.client_coordinates().x);
            },
            onpointermove: move |evt: PointerEvent| {
                if *dragging.peek() {
                    apply_seek(evt.client_coordinates().x);
                }
            },
            onpointerup: move |evt: PointerEvent| {
                dragging.set(false);
                dom::release_pointer_capture(&slider_id.peek(), evt.data().pointer_id());
            },
            onpointercancel: move |evt: PointerEvent| {
                dragging.set(false);
                dom::release_pointer_capture(&slider_id.peek(), evt.data().pointer_id());
            },
            onlostpointercapture: move |_| dragging.set(false),
            onkeydown: move |evt: KeyboardEvent| {
                match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => {
                        evt.prevent_default();
                        let next = *ctx.current_time.read() + 5.0;
                        ctx.seek(next);
                    }
                    Key::Named(NamedKey::ArrowLeft) => {
                        evt.prevent_default();
                        let next = *ctx.current_time.read() - 5.0;
                        ctx.seek(next);
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        ctx.seek(0.0);
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        ctx.seek(max as f64);
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`VolumeSlider`].
#[derive(Props, Clone, PartialEq)]
pub struct VolumeSliderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional volume track / thumb children.
    #[props(default)]
    pub children: Element,
}

/// Keyboard- and pointer-accessible volume slider (`role="slider"`, `0..=100`).
#[component]
pub fn VolumeSlider(props: VolumeSliderProps) -> Element {
    let mut ctx = use_audio_player();
    let slider_id = use_unique_id();
    let mut dragging = use_signal(|| false);
    let pct = ((*ctx.volume.read()) * 100.0).round() as i32;
    let sid = slider_id.read().clone();
    let mut apply_volume = move |client_x: f64| {
        if let Some(ratio) = pointer_ratio(&slider_id.peek(), client_x) {
            ctx.set_volume(ratio as f32);
        }
    };
    rsx! {
        button {
            id: "{sid}",
            r#type: "button",
            role: "slider",
            aria_label: "Volume",
            aria_valuemin: "0",
            aria_valuemax: "100",
            aria_valuenow: "{pct}",
            "data-slot": "audio-volume",
            onpointerdown: move |evt: PointerEvent| {
                dragging.set(true);
                dom::set_pointer_capture(&slider_id.peek(), evt.data().pointer_id());
                apply_volume(evt.client_coordinates().x);
            },
            onpointermove: move |evt: PointerEvent| {
                if *dragging.peek() {
                    apply_volume(evt.client_coordinates().x);
                }
            },
            onpointerup: move |evt: PointerEvent| {
                dragging.set(false);
                dom::release_pointer_capture(&slider_id.peek(), evt.data().pointer_id());
            },
            onpointercancel: move |evt: PointerEvent| {
                dragging.set(false);
                dom::release_pointer_capture(&slider_id.peek(), evt.data().pointer_id());
            },
            onlostpointercapture: move |_| dragging.set(false),
            onkeydown: move |evt: KeyboardEvent| {
                match evt.key() {
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        let next = *ctx.volume.read() + 0.05f32;
                        ctx.set_volume(next);
                    }
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        let next = *ctx.volume.read() - 0.05f32;
                        ctx.set_volume(next);
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        ctx.set_volume(0.0);
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        ctx.set_volume(1.0);
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
