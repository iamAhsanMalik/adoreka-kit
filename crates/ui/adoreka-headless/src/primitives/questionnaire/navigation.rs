//! Navigation, header, and progress controls for [`super::Root`] questionnaires.

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::{QuestionnaireCtx, StepCtx};
use crate::core::attributes::extract_id_attr;
use crate::core::{merge_attributes, use_unique_id};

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
    let idx_prop = props.index;
    let mut index = use_signal(|| idx_prop);
    use_effect(use_reactive!(|(idx_prop,)| {
        if *index.peek() != idx_prop {
            index.set(idx_prop);
        }
    }));
    let mut next_question = use_hook(|| CopyValue::new(0usize));
    let title_id = use_signal(|| None::<String>);
    use_context_provider(|| StepCtx { index, next_question, title_id });
    if (ctx.step)() != idx_prop {
        next_question.set(0);
        return rsx! {};
    }
    rsx! { section { "data-slot": "questionnaire-step", ..props.attributes, {props.children} } }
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
    let gen_id = use_unique_id();
    let root_ctx = try_use_context::<QuestionnaireCtx>();
    let step_ctx = try_use_context::<StepCtx>();
    let explicit = extract_id_attr(&props.attributes);
    let title_id = explicit.unwrap_or_else(|| gen_id.read().clone());
    let target_sig = step_ctx.map(|s| s.title_id).or_else(|| root_ctx.map(|r| r.title_id));
    let id_for_fx = title_id.clone();
    use_effect(use_reactive!(|(id_for_fx,)| {
        if let Some(mut sig) = target_sig
            && sig.peek().as_deref() != Some(id_for_fx.as_str())
        {
            sig.set(Some(id_for_fx));
        }
    }));
    let id_for_drop = title_id.clone();
    use_drop(move || {
        if let Some(mut sig) = target_sig
            && sig.try_peek().is_ok_and(|cur| cur.as_deref() == Some(id_for_drop.as_str()))
            && let Ok(mut g) = sig.try_write()
        {
            *g = None;
        }
    });
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", title_id, None, false)], props.attributes]);
    rsx! { h2 { "data-slot": "questionnaire-title", ..merged, {props.children} } }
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
    /// Accessible label for the step progressbar.
    #[props(default = "Questionnaire progress".to_string())]
    pub aria_label: String,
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
    // Precision is exact for realistic step counts.
    #[allow(clippy::cast_precision_loss)]
    let pct = (cur as f64 / total as f64) * 100.0;
    rsx! {
        div {
            role: "progressbar",
            aria_label: "{props.aria_label}",
            aria_valuemin: "1",
            aria_valuemax: "{total}",
            aria_valuenow: "{cur}",
            "data-slot": "questionnaire-progress",
            ..props.attributes,
            div { style: "width: {pct:.1}%;" }
        }
    }
}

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
    let total = (*ctx.total_steps.read()).max(1);
    let cur = (ctx.step)();
    let at_end = cur + 1 >= total;
    rsx! {
        button {
            r#type: "button",
            disabled: at_end,
            "data-slot": "questionnaire-next",
            onclick: move |_| ctx.set_step.call((cur + 1).min(total - 1)),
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

/// Native submit button triggering the enclosing questionnaire `<form>` `onsubmit` once.
#[component]
pub fn Submit(props: SubmitProps) -> Element {
    rsx! {
        button {
            r#type: "submit",
            "data-slot": "questionnaire-submit",
            ..props.attributes,
            {props.children}
        }
    }
}
