//! Accessible split-pane resizable panel primitives (`role="separator"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{data_flag, dom, merge_attributes, use_controlled, use_unique_id};

/// Split layout orientation emitted as `data-orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Orientation {
    /// Side-by-side panes resized horizontally.
    #[default]
    Horizontal,
    /// Stacked panes resized vertically.
    Vertical,
}

impl Orientation {
    /// Returns the `data-orientation` / `aria-orientation` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

#[derive(Clone, Copy)]
struct ResizableCtx {
    orientation: Signal<Orientation>,
    dragging: Signal<bool>,
    size_pct: Memo<f64>,
    set_size_pct: Callback<f64>,
    min_pct: Signal<f64>,
    max_pct: Signal<f64>,
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Split direction.
    #[props(default)]
    pub orientation: Orientation,
    /// Controlled primary panel percentage (`0..=100`).
    #[props(default)]
    pub size: Option<f64>,
    /// Initial primary panel percentage (`0..=100`).
    #[props(default = 50.0)]
    pub default_size: f64,
    /// Minimum primary panel percentage.
    #[props(default = 15.0)]
    pub min_size: f64,
    /// Maximum primary panel percentage.
    #[props(default = 85.0)]
    pub max_size: f64,
    /// Callback fired when the primary panel percentage changes.
    #[props(default)]
    pub on_size_change: Option<EventHandler<f64>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Panel`] and [`Handle`] elements.
    pub children: Element,
}

/// Top-level resizable split container.
#[component]
pub fn Group(props: GroupProps) -> Element {
    let (init_min, init_max) = normalize_bounds(props.min_size, props.max_size);
    let orient_prop = props.orientation;
    let group_id = use_unique_id();
    use_sync_explicit_id(group_id, &props.attributes);
    let mut dragging = use_signal(|| false);
    let mut orientation = use_signal(|| orient_prop);
    let mut min_pct = use_signal(|| init_min);
    let mut max_pct = use_signal(|| init_max);
    use_effect(use_reactive!(|(orient_prop, init_min, init_max)| {
        if *orientation.peek() != orient_prop {
            orientation.set(orient_prop);
        }
        if (*min_pct.peek() - init_min).abs() > f64::EPSILON {
            min_pct.set(init_min);
        }
        if (*max_pct.peek() - init_max).abs() > f64::EPSILON {
            max_pct.set(init_max);
        }
    }));
    let size_prop = props.size;
    let mut controlled_size = use_signal(|| size_prop);
    use_effect(use_reactive!(|(size_prop,)| {
        let changed = match (*controlled_size.peek(), size_prop) {
            (Some(a), Some(b)) => (a - b).abs() > f64::EPSILON || a.is_nan() != b.is_nan(),
            (None, None) => false,
            _ => true,
        };
        if changed {
            controlled_size.set(size_prop);
        }
    }));
    let on_size_change_prop = props.on_size_change;
    let mut on_size_change_sig = use_signal(|| on_size_change_prop);
    use_effect(use_reactive!(|(on_size_change_prop,)| {
        if *on_size_change_sig.peek() != on_size_change_prop {
            on_size_change_sig.set(on_size_change_prop);
        }
    }));
    let on_size_change = use_callback(move |next: f64| {
        if let Some(handler) = *on_size_change_sig.peek() {
            handler.call(next);
        }
    });
    let initial = clamp_pct(props.default_size, init_min, init_max);
    let (raw_size, set_raw_size) = use_controlled(controlled_size.into(), initial, on_size_change);
    let size_pct = use_memo(move || clamp_pct(raw_size(), *min_pct.read(), *max_pct.read()));
    let set_size_pct = use_callback(move |next: f64| {
        set_raw_size.call(clamp_pct(next, *min_pct.peek(), *max_pct.peek()));
    });
    use_context_provider(|| ResizableCtx {
        orientation,
        dragging,
        size_pct,
        set_size_pct,
        min_pct,
        max_pct,
    });
    let gid = group_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", gid, None, false)], props.attributes]);
    rsx! {
        div {
            "data-slot": "resizable-group",
            "data-orientation": orientation.read().as_str(),
            onpointermove: move |evt: PointerEvent| {
                if !*dragging.peek() {
                    return;
                }
                if let Some((left, top, width, height)) = dom::get_element_rect(&group_id.peek()) {
                    let c = evt.client_coordinates();
                    let pct = match *orientation.peek() {
                        Orientation::Horizontal if width > 0.0 => (c.x - left) / width * 100.0,
                        Orientation::Vertical if height > 0.0 => (c.y - top) / height * 100.0,
                        _ => return,
                    };
                    set_size_pct.call(pct);
                }
            },
            onpointerup: move |_| dragging.set(false),
            onpointercancel: move |_| dragging.set(false),
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Marks this panel as the primary resized pane when `true`.
    #[props(default = false)]
    pub primary: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Panel contents.
    pub children: Element,
}

/// Individual pane sized by the enclosing [`Group`] percentage.
#[component]
pub fn Panel(props: PanelProps) -> Element {
    let ctx = use_context::<ResizableCtx>();
    let pct = if props.primary { *ctx.size_pct.read() } else { 100.0 - *ctx.size_pct.read() };
    let base_attrs = vec![Attribute::new("style", format!("flex-basis: {pct:.1}%;"), None, false)];
    let merged = merge_attributes(vec![base_attrs, props.attributes]);
    rsx! {
        div {
            "data-slot": "resizable-panel",
            "data-primary": data_flag(props.primary),
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Handle`].
#[derive(Props, Clone, PartialEq)]
pub struct HandleProps {
    /// Accessible separator label.
    #[props(default = "Resize panels".to_string())]
    pub aria_label: String,
    /// Step size per arrow key press.
    #[props(default = 5.0)]
    pub step: f64,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Keyboard-adjustable split handle (`role="separator"`, `aria-value*`).
#[component]
pub fn Handle(props: HandleProps) -> Element {
    let mut ctx = use_context::<ResizableCtx>();
    let handle_id = use_unique_id();
    use_sync_explicit_id(handle_id, &props.attributes);
    let hid = handle_id.read().clone();
    let cur = (*ctx.size_pct.read()).round() as i32;
    let min = (*ctx.min_pct.read()).round() as i32;
    let max = (*ctx.max_pct.read()).round() as i32;
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", hid, None, false)], props.attributes]);
    rsx! {
        button {
            r#type: "button",
            role: "separator",
            aria_label: "{props.aria_label}",
            aria_orientation: ctx.orientation.read().as_str(),
            aria_valuemin: "{min}",
            aria_valuemax: "{max}",
            aria_valuenow: "{cur}",
            "data-slot": "resizable-handle",
            onpointerdown: move |evt: PointerEvent| {
                evt.prevent_default();
                ctx.dragging.set(true);
                dom::set_pointer_capture(&handle_id.peek(), evt.data().pointer_id());
            },
            onpointerup: move |evt: PointerEvent| {
                ctx.dragging.set(false);
                dom::release_pointer_capture(&handle_id.peek(), evt.data().pointer_id());
            },
            onpointercancel: move |evt: PointerEvent| {
                ctx.dragging.set(false);
                dom::release_pointer_capture(&handle_id.peek(), evt.data().pointer_id());
            },
            onlostpointercapture: move |_| ctx.dragging.set(false),
            onkeydown: move |evt: KeyboardEvent| {
                let step = if props.step.is_finite() { props.step } else { 0.0 };
                let orient = *ctx.orientation.peek();
                let cur = *ctx.size_pct.peek();
                let next = match (orient, evt.key()) {
                    (Orientation::Horizontal, Key::Named(NamedKey::ArrowRight))
                    | (Orientation::Vertical, Key::Named(NamedKey::ArrowDown)) => cur + step,
                    (Orientation::Horizontal, Key::Named(NamedKey::ArrowLeft))
                    | (Orientation::Vertical, Key::Named(NamedKey::ArrowUp)) => cur - step,
                    (_, Key::Named(NamedKey::Home)) => *ctx.min_pct.peek(),
                    (_, Key::Named(NamedKey::End)) => *ctx.max_pct.peek(),
                    _ => return,
                };
                evt.prevent_default();
                ctx.set_size_pct.call(next);
            },
            ..merged,
        }
    }
}

fn normalize_bounds(min_size: f64, max_size: f64) -> (f64, f64) {
    let min_pct = if min_size.is_finite() { min_size.clamp(0.0, 100.0) } else { 0.0 };
    let max_raw = if max_size.is_finite() { max_size.clamp(0.0, 100.0) } else { 100.0 };
    if min_pct <= max_raw { (min_pct, max_raw) } else { (min_pct, min_pct) }
}

fn clamp_pct(value: f64, min_pct: f64, max_pct: f64) -> f64 {
    let (lo, hi) = normalize_bounds(min_pct, max_pct);
    if value.is_finite() { value.clamp(lo, hi) } else { lo }
}
