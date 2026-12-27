//! Navigation and submission controls for [`super::Root`] questionnaires.

use dioxus::prelude::*;

use super::QuestionnaireCtx;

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
