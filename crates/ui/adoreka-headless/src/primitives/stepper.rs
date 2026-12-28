//! Accessible multi-step workflow stepper primitives (`aria-current="step"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{RovingState, data_flag, use_controlled, use_roving_state};

/// Stepper layout axis emitted as `data-orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepperOrientation {
    /// Horizontal step sequence.
    #[default]
    Horizontal,
    /// Vertical step sequence.
    Vertical,
}

impl StepperOrientation {
    /// Returns the `data-orientation` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Completion state of a step relative to the active step index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    /// Not yet reached.
    Pending,
    /// Currently active step.
    Active,
    /// Already completed step.
    Completed,
}

impl StepState {
    /// Returns the `data-state` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Active => "active",
            Self::Completed => "completed",
        }
    }
}

#[derive(Clone, Copy)]
struct StepperCtx {
    active_step: Memo<usize>,
    set_step: Callback<usize>,
    orientation: Signal<StepperOrientation>,
    roving: RovingState,
}

#[derive(Clone, Copy)]
struct StepItemCtx {
    step: Signal<usize>,
    disabled: ReadSignal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled active step index.
    pub active_step: ReadSignal<Option<usize>>,
    /// Default active step when uncontrolled.
    #[props(default = 0)]
    pub default_step: usize,
    /// Layout orientation.
    #[props(default)]
    pub orientation: StepperOrientation,
    /// Callback invoked when a step trigger is clicked.
    #[props(default)]
    pub on_step_change: Callback<usize>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] and [`Separator`] elements.
    pub children: Element,
}

/// Top-level stepper ordered list (`<ol>`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let (active_step, set_step) =
        use_controlled(props.active_step, props.default_step, props.on_step_change);
    let orient_prop = props.orientation;
    let mut orientation = use_signal(|| orient_prop);
    use_effect(use_reactive!(|(orient_prop,)| {
        if *orientation.peek() != orient_prop {
            orientation.set(orient_prop);
        }
    }));
    let roving = use_roving_state(props.default_step);
    use_effect(move || {
        let cur = (active_step)();
        roving.set_focused(cur);
    });
    use_context_provider(|| StepperCtx { active_step, set_step, orientation, roving });
    rsx! {
        ol {
            "data-slot": "stepper",
            "data-orientation": orientation.read().as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Zero-based step index.
    pub step: usize,
    /// Disables interaction with this step when `true`.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`], [`Indicator`], [`Title`], and [`Description`].
    pub children: Element,
}

/// Individual step entry (`<li>`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx = use_context::<StepperCtx>();
    let step_prop = props.step;
    let mut step = use_signal(|| step_prop);
    use_effect(use_reactive!(|(step_prop,)| {
        if *step.peek() != step_prop {
            step.set(step_prop);
        }
    }));
    let active = (ctx.active_step)();
    let state = step_state(*step.read(), active);
    let is_disabled = (props.disabled)();
    use_context_provider(|| StepItemCtx { step, disabled: props.disabled });
    rsx! {
        li {
            "data-slot": "stepper-item",
            "data-state": state.as_str(),
            "data-completed": data_flag(state == StepState::Completed),
            "data-disabled": data_flag(is_disabled),
            ..props.attributes,
            {props.children}
        }
    }
}

const fn step_state(step: usize, active: usize) -> StepState {
    if step < active {
        StepState::Completed
    } else if step == active {
        StepState::Active
    } else {
        StepState::Pending
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Disables this trigger when `true`.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Step trigger label.
    pub children: Element,
}

/// Button activating the enclosing [`Item`]'s step (`aria-current="step"` when active).
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<StepperCtx>();
    let item = use_context::<StepItemCtx>();
    let step_idx = *item.step.read();
    let state = step_state(step_idx, (ctx.active_step)());
    let is_disabled = (item.disabled)() || (props.disabled)();
    let item_id = ctx.roving.item_id(step_idx);
    ctx.roving.register(step_idx, item_id.clone(), is_disabled);
    let tab_index = if !is_disabled && ctx.roving.is_tab_stop(step_idx) { 0 } else { -1 };
    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            disabled: is_disabled,
            tabindex: "{tab_index}",
            aria_current: (state == StepState::Active).then_some("step"),
            "data-slot": "stepper-trigger",
            "data-state": state.as_str(),
            "data-disabled": data_flag(is_disabled),
            onmounted: move |evt| ctx.roving.register_mounted(step_idx, evt.data()),
            onfocus: move |_| {
                if !is_disabled {
                    ctx.roving.set_focused(step_idx);
                }
            },
            onclick: move |_| {
                if !is_disabled {
                    ctx.roving.set_focused(step_idx);
                    ctx.set_step.call(step_idx);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if is_disabled {
                    return;
                }
                let horiz = *ctx.orientation.peek() == StepperOrientation::Horizontal;
                match (horiz, evt.key()) {
                    (true, Key::Named(NamedKey::ArrowRight))
                    | (false, Key::Named(NamedKey::ArrowDown)) => {
                        ctx.roving.focus_move(step_idx, 1, true);
                    }
                    (true, Key::Named(NamedKey::ArrowLeft))
                    | (false, Key::Named(NamedKey::ArrowUp)) => {
                        ctx.roving.focus_move(step_idx, -1, true);
                    }
                    (_, Key::Named(NamedKey::Home)) => {
                        ctx.roving.focus_first();
                    }
                    (_, Key::Named(NamedKey::End)) => {
                        ctx.roving.focus_last();
                    }
                    _ => return,
                }
                evt.prevent_default();
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Step number or checkmark icon.
    pub children: Element,
}

/// Visual badge showing step number or completion status.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<StepperCtx>();
    let item = use_context::<StepItemCtx>();
    let state = step_state(*item.step.read(), (ctx.active_step)());
    rsx! {
        span {
            "data-slot": "stepper-indicator",
            "data-state": state.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Step heading text.
    pub children: Element,
}

/// Step heading label.
#[component]
pub fn Title(props: TitleProps) -> Element {
    rsx! { span { "data-slot": "stepper-title", ..props.attributes, {props.children} } }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Step supporting text.
    pub children: Element,
}

/// Step supporting description.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    rsx! { span { "data-slot": "stepper-description", ..props.attributes, {props.children} } }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Decorative connector line between steps (`<li role="presentation" aria-hidden="true">`).
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    let ctx = use_context::<StepperCtx>();
    rsx! {
        li {
            role: "presentation",
            aria_hidden: "true",
            "data-slot": "stepper-separator",
            "data-orientation": ctx.orientation.read().as_str(),
            ..props.attributes,
        }
    }
}
