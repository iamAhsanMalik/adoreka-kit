//! Accessible multi-step workflow stepper primitives (`aria-current="step"`).

use dioxus::prelude::*;

use crate::core::{data_flag, use_controlled};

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
}

#[derive(Clone, Copy)]
struct StepItemCtx {
    step: Signal<usize>,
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
    use_context_provider(|| StepperCtx { active_step, set_step, orientation });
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
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`], [`Indicator`], [`Title`], and [`Description`].
    pub children: Element,
}

/// Individual step entry (`<li>`, `aria-current="step"` when active).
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
    use_context_provider(|| StepItemCtx { step });
    rsx! {
        li {
            aria_current: (state == StepState::Active).then_some("step"),
            "data-slot": "stepper-item",
            "data-state": state.as_str(),
            "data-completed": data_flag(state == StepState::Completed),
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
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Step trigger label.
    pub children: Element,
}

/// Button activating the enclosing [`Item`]'s step.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<StepperCtx>();
    let item = use_context::<StepItemCtx>();
    let state = step_state(*item.step.read(), (ctx.active_step)());
    rsx! {
        button {
            r#type: "button",
            "data-slot": "stepper-trigger",
            "data-state": state.as_str(),
            onclick: move |_| ctx.set_step.call(*item.step.peek()),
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
