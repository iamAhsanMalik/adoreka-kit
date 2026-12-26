//! Headless theme-toggle primitive supporting icon, pill, and segmented layouts.

use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag};
use crate::primitives::theme::ThemeMode;

/// Visual layout mode emitted via `data-variant` on [`ThemeToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeToggleVariant {
    /// Single compact icon button cycling color modes.
    #[default]
    Icon,
    /// Single pill button cycling color modes with an optional text label.
    Pill,
    /// Three-option segmented radiogroup (`Light`, `Dark`, `System`).
    Segmented,
}

impl ThemeToggleVariant {
    /// Returns the canonical lowercase token string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Icon => "icon",
            Self::Pill => "pill",
            Self::Segmented => "segmented",
        }
    }
}

/// Accessible color-scheme switcher supporting controlled and uncontrolled usage.
#[component]
pub fn ThemeToggle(
    /// Controlled theme mode override.
    #[props(default)]
    mode: Option<ThemeMode>,
    /// Initial theme mode when uncontrolled.
    #[props(default)]
    default_mode: ThemeMode,
    /// Layout mode emitted via `data-variant`.
    #[props(default)]
    toggle_variant: ThemeToggleVariant,
    /// Renders the active mode name beside the toggle indicator when `true`.
    #[props(default = false)]
    show_label: bool,
    /// Invoked whenever the user selects or cycles to a new [`ThemeMode`].
    #[props(default)]
    on_change: Option<EventHandler<ThemeMode>>,
    /// Additional attributes forwarded to the root element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut internal_mode = use_signal(|| default_mode);
    let current = mode.unwrap_or_else(|| *internal_mode.read());
    let mut select_mode = move |next: ThemeMode| {
        if mode.is_none() {
            internal_mode.set(next);
        }
        if let Some(handler) = on_change {
            handler.call(next);
        }
    };

    if toggle_variant == ThemeToggleVariant::Segmented {
        let modes = [ThemeMode::Light, ThemeMode::Dark, ThemeMode::System];
        return rsx! {
            div {
                role: "group",
                "aria-label": "Color theme",
                "data-slot": "theme-toggle",
                "data-mode": current.as_str(),
                "data-variant": toggle_variant.as_str(),
                ..attributes,
                for candidate in modes {
                    {
                        let active = current == candidate;
                        let label = mode_label(candidate);
                        rsx! {
                            button {
                                key: "{candidate.as_str()}",
                                r#type: "button",
                                "data-slot": "theme-toggle-option",
                                "data-mode": candidate.as_str(),
                                "data-active": data_flag(active),
                                aria_pressed: aria_bool(active),
                                onclick: move |_| select_mode(candidate),
                                {label}
                            }
                        }
                    }
                }
            }
        };
    }

    let next_mode = current.next();
    let label = mode_label(current);
    let accessible = format!("{label} — switch color theme to {}", mode_label(next_mode));

    rsx! {
        button {
            r#type: "button",
            "data-slot": "theme-toggle",
            "data-mode": current.as_str(),
            "data-variant": toggle_variant.as_str(),
            "aria-label": accessible,
            aria_pressed: aria_bool(current == ThemeMode::Dark),
            onclick: move |_| select_mode(next_mode),
            ..attributes,
            if show_label {
                span { "data-slot": "theme-toggle-label", {label} }
            }
        }
    }
}

const fn mode_label(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Light => "Light",
        ThemeMode::Dark => "Dark",
        ThemeMode::System => "System",
    }
}
