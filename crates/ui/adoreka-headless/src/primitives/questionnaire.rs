//! Accessible multi-step questionnaire and survey primitives.

use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_controlled};

/// Toggles `option` inside `selected` in single- or multi-choice mode.
pub fn toggle_answer(selected: &[String], option: &str, multiple: bool) -> Vec<String> {
    if !multiple {
        return vec![option.to_string()];
    }
    let mut next = selected.to_vec();
    if let Some(pos) = next.iter().position(|s| s == option) {
        next.remove(pos);
    } else {
        next.push(option.to_string());
    }
    next
}

#[derive(Clone, Copy)]
struct QuestionnaireCtx {
    step: Memo<usize>,
    set_step: Callback<usize>,
    total_steps: usize,
    on_submit: Callback<()>,
}

#[derive(Clone, Copy)]
struct QuestionCtx {
    multiple: bool,
    selected: Signal<Vec<String>>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled current step index.
    pub step: ReadSignal<Option<usize>>,
    /// Default step index when uncontrolled.
    #[props(default = 0)]
    pub default_step: usize,
    /// Total number of questionnaire steps (`>= 1`).
    #[props(default = 1)]
    pub total_steps: usize,
    /// Callback fired when step changes.
    #[props(default)]
    pub on_step_change: Callback<usize>,
    /// Callback fired when submitted.
    #[props(default)]
    pub on_submit: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Questionnaire children.
    pub children: Element,
}

/// Top-level questionnaire coordinator (`<form>`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let total_steps = props.total_steps.max(1);
    let (step, set_step) =
        use_controlled(props.step, props.default_step.min(total_steps - 1), props.on_step_change);
    use_context_provider(|| QuestionnaireCtx {
        step,
        set_step,
        total_steps,
        on_submit: props.on_submit,
    });
    rsx! {
        form {
            "data-slot": "questionnaire",
            onsubmit: move |evt| {
                evt.prevent_default();
                props.on_submit.call(());
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header children.
    pub children: Element,
}

/// Questionnaire header slot.
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! { header { "data-slot": "questionnaire-header", ..props.attributes, {props.children} } }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Heading text.
    pub children: Element,
}

/// Questionnaire heading.
#[component]
pub fn Title(props: TitleProps) -> Element {
    rsx! { h2 { "data-slot": "questionnaire-title", ..props.attributes, {props.children} } }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting copy.
    pub children: Element,
}

/// Questionnaire description text.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    rsx! { p { "data-slot": "questionnaire-description", ..props.attributes, {props.children} } }
}

/// Props for [`Progress`].
#[derive(Props, Clone, PartialEq)]
pub struct ProgressProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Step progress indicator (`role="progressbar"`).
#[component]
pub fn Progress(props: ProgressProps) -> Element {
    let ctx = use_context::<QuestionnaireCtx>();
    let cur = ((ctx.step)() + 1).min(ctx.total_steps);
    let pct = (cur as f64 / ctx.total_steps as f64) * 100.0;
    rsx! {
        div {
            role: "progressbar",
            aria_valuemin: "1",
            aria_valuemax: "{ctx.total_steps}",
            aria_valuenow: "{cur}",
            "data-slot": "questionnaire-progress",
            ..props.attributes,
            div { style: "width: {pct:.1}%;" }
        }
    }
}

/// Props for [`Step`].
#[derive(Props, Clone, PartialEq)]
pub struct StepProps {
    /// Zero-based step index.
    pub index: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Step body content.
    pub children: Element,
}

/// Individual step panel visible only when active.
#[component]
pub fn Step(props: StepProps) -> Element {
    let ctx = use_context::<QuestionnaireCtx>();
    if (ctx.step)() != props.index {
        return rsx! {};
    }
    rsx! { section { "data-slot": "questionnaire-step", ..props.attributes, {props.children} } }
}

/// Props for [`Question`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionProps {
    /// Allows selecting multiple answers when `true`.
    #[props(default = false)]
    pub multiple: bool,
    /// Initial selected options.
    #[props(default)]
    pub default_value: Vec<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Question prompt and [`OptionItem`] children.
    pub children: Element,
}

/// Question group (`role="group"` or `role="radiogroup"`).
#[component]
pub fn Question(props: QuestionProps) -> Element {
    let selected = use_signal(|| props.default_value);
    use_context_provider(|| QuestionCtx { multiple: props.multiple, selected });
    rsx! {
        div {
            role: if props.multiple { "group" } else { "radiogroup" },
            "data-slot": "questionnaire-question",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`OptionItem`].
#[derive(Props, Clone, PartialEq)]
pub struct OptionProps {
    /// Answer value token.
    pub value: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Option label.
    pub children: Element,
}

/// Selectable answer button (`role="checkbox"` or `role="radio"`).
#[component]
pub fn OptionItem(props: OptionProps) -> Element {
    let mut qctx = use_context::<QuestionCtx>();
    let is_selected = qctx.selected.read().contains(&props.value);
    let val = props.value.clone();
    rsx! {
        button {
            r#type: "button",
            role: if qctx.multiple { "checkbox" } else { "radio" },
            aria_checked: aria_bool(is_selected),
            "data-slot": "questionnaire-option",
            "data-selected": data_flag(is_selected),
            onclick: move |_| {
                let next = toggle_answer(&qctx.selected.read(), &val, qctx.multiple);
                qctx.selected.set(next);
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching upstream naming (`Questionnaire::Option`).
pub use OptionItem as Option;

/// Props for [`Navigation`].
#[derive(Props, Clone, PartialEq)]
pub struct NavigationProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Navigation buttons.
    pub children: Element,
}

/// Footer container for step navigation buttons.
#[component]
pub fn Navigation(props: NavigationProps) -> Element {
    rsx! { div { "data-slot": "questionnaire-nav", ..props.attributes, {props.children} } }
}

/// Props for [`Prev`].
#[derive(Props, Clone, PartialEq)]
pub struct PrevProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button label.
    pub children: Element,
}

/// Moves backward one questionnaire step.
#[component]
pub fn Prev(props: PrevProps) -> Element {
    let ctx = use_context::<QuestionnaireCtx>();
    let cur = (ctx.step)();
    rsx! {
        button {
            r#type: "button",
            disabled: cur == 0,
            "data-slot": "questionnaire-prev",
            onclick: move |_| ctx.set_step.call(cur.saturating_sub(1)),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Next`].
#[derive(Props, Clone, PartialEq)]
pub struct NextProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button label.
    pub children: Element,
}

/// Moves forward one questionnaire step.
#[component]
pub fn Next(props: NextProps) -> Element {
    let ctx = use_context::<QuestionnaireCtx>();
    let cur = (ctx.step)();
    let at_end = cur + 1 >= ctx.total_steps;
    rsx! {
        button {
            r#type: "button",
            disabled: at_end,
            "data-slot": "questionnaire-next",
            onclick: move |_| ctx.set_step.call((cur + 1).min(ctx.total_steps - 1)),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Submit`].
#[derive(Props, Clone, PartialEq)]
pub struct SubmitProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button label.
    pub children: Element,
}

/// Submit button invoking the enclosing questionnaire's `on_submit` callback.
#[component]
pub fn Submit(props: SubmitProps) -> Element {
    let ctx = use_context::<QuestionnaireCtx>();
    rsx! {
        button {
            r#type: "submit",
            "data-slot": "questionnaire-submit",
            onclick: move |_| ctx.on_submit.call(()),
            ..props.attributes,
            {props.children}
        }
    }
}
