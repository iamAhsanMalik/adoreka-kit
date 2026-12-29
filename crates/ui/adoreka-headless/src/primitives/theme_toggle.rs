//! Headless theme-toggle primitive supporting icon, pill, and segmented layouts.

use dioxus::prelude::*;

use crate::core::{RovingState, aria_bool, data_flag, use_roving_state};
use crate::primitives::theme::{ThemeContext, ThemeMode};

const SEGMENTED_MODES: [ThemeMode; 3] = [ThemeMode::Light, ThemeMode::Dark, ThemeMode::System];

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

/// Accessible color-scheme switcher supporting controlled, context-bound, and uncontrolled usage.
#[component]
pub fn ThemeToggle(
    /// Controlled theme mode override.
    #[props(default)]
    mode: Option<ThemeMode>,
    /// Initial theme mode when uncontrolled and no [`ThemeContext`] is present.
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
    let theme_ctx = try_use_context::<ThemeContext>();
    let mut internal_mode = use_signal(|| default_mode);
    let current = match (mode, theme_ctx) {
        (Some(explicit), _) => explicit,
        (None, Some(ctx)) => *ctx.mode.read(),
        (None, None) => *internal_mode.read(),
    };
    let active_idx = SEGMENTED_MODES.iter().position(|&m| m == current).unwrap_or(0);
    let roving = use_roving_state(active_idx);
    roving.sync_items(
        SEGMENTED_MODES.iter().enumerate().map(|(idx, _)| (roving.item_id(idx), false)).collect(),
    );
    use_effect(use_reactive!(|(active_idx,)| {
        roving.set_focused(active_idx);
    }));

    let mut select_mode = move |next: ThemeMode| {
        match (mode, theme_ctx) {
            (Some(_), _) => {}
            (None, Some(mut ctx)) => ctx.set_mode(next),
            (None, None) => internal_mode.set(next),
        }
        if let Some(handler) = on_change {
            handler.call(next);
        }
    };

    if toggle_variant == ThemeToggleVariant::Segmented {
        return render_segmented_toggle(current, toggle_variant, roving, select_mode, attributes);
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
            onclick: move |_| select_mode(next_mode),
            ..attributes,
            if show_label {
                span { "data-slot": "theme-toggle-label", {label} }
            }
        }
    }
}

fn render_segmented_toggle(
    current: ThemeMode,
    toggle_variant: ThemeToggleVariant,
    roving: RovingState,
    mut select_mode: impl FnMut(ThemeMode) + Copy + 'static,
    attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        div {
            role: "radiogroup",
            "aria-label": "Color theme",
            "data-slot": "theme-toggle",
            "data-mode": current.as_str(),
            "data-variant": toggle_variant.as_str(),
            ..attributes,
            for (idx, candidate) in SEGMENTED_MODES.into_iter().enumerate() {
                {
                    let active = current == candidate;
                    let label = mode_label(candidate);
                    let id = roving.item_id(idx);
                    let tab_index = if roving.is_tab_stop(idx) { "0" } else { "-1" };
                    rsx! {
                        button {
                            key: "{candidate.as_str()}",
                            id: "{id}",
                            r#type: "button",
                            role: "radio",
                            tabindex: "{tab_index}",
                            "data-slot": "theme-toggle-option",
                            "data-mode": candidate.as_str(),
                            "data-active": data_flag(active),
                            aria_checked: aria_bool(active),
                            onmounted: move |evt: MountedEvent| roving.register_mounted(idx, evt.data()),
                            onfocus: move |_| roving.set_focused(idx),
                            onclick: move |_| {
                                roving.set_focused(idx);
                                select_mode(candidate);
                            },
                            onkeydown: move |evt: KeyboardEvent| {
                                let target = match evt.key() {
                                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => {
                                        Some(roving.focus_move(idx, 1, true))
                                    }
                                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => {
                                        Some(roving.focus_move(idx, -1, true))
                                    }
                                    Key::Named(NamedKey::Home) => Some(roving.focus_first()),
                                    Key::Named(NamedKey::End) => Some(roving.focus_last()),
                                    _ => None,
                                };
                                if let Some(next_idx) = target
                                    && let Some(&next_mode) = SEGMENTED_MODES.get(next_idx)
                                {
                                    evt.prevent_default();
                                    select_mode(next_mode);
                                }
                            },
                            {label}
                        }
                    }
                }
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
