//! Accessible multi-step questionnaire and survey primitives preserving answers across steps.

use std::collections::HashMap;

use dioxus::prelude::*;

mod navigation;

use crate::core::{aria_bool, data_flag, use_controlled};

pub use navigation::{
    Navigation, NavigationProps, Next, NextProps, Prev, PrevProps, Submit, SubmitProps,
};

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
pub(super) struct QuestionnaireCtx {
    pub step: Memo<usize>,
    pub set_step: Callback<usize>,
    pub total_steps: Signal<usize>,
    answers: Signal<HashMap<String, Vec<String>>>,
}

#[derive(Clone, Copy)]
struct StepCtx {
    index: usize,
}

#[derive(Clone)]
struct QuestionCtx {
    key: String,
    multiple: bool,
    fallback: Signal<Vec<String>>,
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
    /// Callback fired once when submitted.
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
    let total_prop = props.total_steps.max(1);
    let mut total_steps = use_signal(|| total_prop);
    use_effect(use_reactive!(|(total_prop,)| {
        if *total_steps.peek() != total_prop {
            total_steps.set(total_prop);
        }
    }));
    let (step, set_step) =
        use_controlled(props.step, props.default_step.min(total_prop - 1), props.on_step_change);
    let answers = use_signal(HashMap::<String, Vec<String>>::new);
    use_context_provider(|| QuestionnaireCtx { step, set_step, total_steps, answers });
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
    let total = (*ctx.total_steps.read()).max(1);
    let cur = ((ctx.step)() + 1).min(total);
    let pct = (cur as f64 / total as f64) * 100.0;
    rsx! {
        div {
            role: "progressbar",
            aria_valuemin: "1",
            aria_valuemax: "{total}",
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
    use_context_provider(|| StepCtx { index: props.index });
    if (ctx.step)() != props.index {
        return rsx! {};
    }
    rsx! { section { "data-slot": "questionnaire-step", ..props.attributes, {props.children} } }
}

/// Props for [`Question`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionProps {
    /// Optional stable answer key (defaults to the enclosing step index).
    #[props(default)]
    pub name: Option<String>,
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

/// Question group (`role="group"` or `role="radiogroup"`) with persisted cross-step answers.
#[component]
pub fn Question(props: QuestionProps) -> Element {
    let step_idx = try_use_context::<StepCtx>().map_or(0, |s| s.index);
    let key = props.name.unwrap_or_else(|| format!("step-{step_idx}"));
    let fallback = use_signal(|| props.default_value);
    use_context_provider(|| QuestionCtx { key, multiple: props.multiple, fallback });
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
    let root_ctx = try_use_context::<QuestionnaireCtx>();
    let is_selected = root_ctx
        .and_then(|r| r.answers.read().get(&qctx.key).map(|v| v.contains(&props.value)))
        .unwrap_or_else(|| qctx.fallback.read().contains(&props.value));
    let val = props.value.clone();
    let key = qctx.key.clone();
    rsx! {
        button {
            r#type: "button",
            role: if qctx.multiple { "checkbox" } else { "radio" },
            aria_checked: aria_bool(is_selected),
            "data-slot": "questionnaire-option",
            "data-selected": data_flag(is_selected),
            onclick: move |_| {
                if let Some(mut root) = root_ctx {
                    let current = root
                        .answers
                        .read()
                        .get(&key)
                        .cloned()
                        .unwrap_or_else(|| qctx.fallback.read().clone());
                    let next = toggle_answer(&current, &val, qctx.multiple);
                    root.answers.write().insert(key.clone(), next);
                } else {
                    let next = toggle_answer(&qctx.fallback.read(), &val, qctx.multiple);
                    qctx.fallback.set(next);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching upstream naming (`Questionnaire::Option`).
pub use OptionItem as Option;
