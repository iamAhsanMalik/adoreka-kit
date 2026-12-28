//! Calendar header, title, and month navigation button components.

use dioxus::prelude::*;

use super::context::CalendarCtx;

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header children ([`MonthTitle`], [`Navigation`]).
    pub children: Element,
}

/// Calendar header row.
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! { div { "data-slot": "calendar-header", ..props.attributes, {props.children} } }
}

/// Props for [`Navigation`].
#[derive(Props, Clone, PartialEq)]
pub struct NavigationProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Month navigation buttons.
    pub children: Element,
}

/// Navigation button container.
#[component]
pub fn Navigation(props: NavigationProps) -> Element {
    rsx! { div { "data-slot": "calendar-nav", ..props.attributes, {props.children} } }
}

/// Props for [`PreviousMonthButton`].
#[derive(Props, Clone, PartialEq)]
pub struct PreviousMonthButtonProps {
    /// Accessible button label.
    #[props(default = "Previous month".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Moves the active calendar view one month backward.
#[component]
pub fn PreviousMonthButton(props: PreviousMonthButtonProps) -> Element {
    let mut ctx = use_context::<CalendarCtx>();
    let is_disabled = ctx.is_prev_month_disabled();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            disabled: is_disabled,
            "data-slot": "calendar-prev",
            onclick: move |_| ctx.shift_view_month(-1),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`NextMonthButton`].
#[derive(Props, Clone, PartialEq)]
pub struct NextMonthButtonProps {
    /// Accessible button label.
    #[props(default = "Next month".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Moves the active calendar view one month forward.
#[component]
pub fn NextMonthButton(props: NextMonthButtonProps) -> Element {
    let mut ctx = use_context::<CalendarCtx>();
    let is_disabled = ctx.is_next_month_disabled();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            disabled: is_disabled,
            "data-slot": "calendar-next",
            onclick: move |_| ctx.shift_view_month(1),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`MonthTitle`].
#[derive(Props, Clone, PartialEq)]
pub struct MonthTitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Live-announced month and year heading (`aria-live="polite"`).
#[component]
pub fn MonthTitle(props: MonthTitleProps) -> Element {
    let ctx = use_context::<CalendarCtx>();
    let view = *ctx.view_date.read();
    rsx! {
        div {
            aria_live: "polite",
            "data-slot": "calendar-title",
            ..props.attributes,
            "{view.month_name()} {view.year}"
        }
    }
}
