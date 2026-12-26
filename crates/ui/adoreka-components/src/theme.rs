//! Layered design-system stylesheet injection and theme/density scope provider.

use adoreka_headless::ThemeMode;
use dioxus::prelude::*;

/// Canonical `--kit-*` design tokens stylesheet (`@layer adoreka.tokens`).
pub const TOKENS_CSS: &str = include_str!("../assets/adoreka-tokens.css");

/// Core interactive, form, selection, date/color, and overlay styles (`@layer adoreka.components`).
pub const CORE_CSS: &str = include_str!("../assets/adoreka-ui-core.css");

/// Navigation, menu, layout, and feedback component styles (`@layer adoreka.components`).
pub const NAVIGATION_CSS: &str = include_str!("../assets/adoreka-ui-navigation.css");

/// Data display, messaging, media, and workspace component styles (`@layer adoreka.components`).
pub const DATA_CSS: &str = include_str!("../assets/adoreka-ui-data.css");

/// Enterprise and app-shell component styles (`@layer adoreka.components`).
pub const ENTERPRISE_CSS: &str = include_str!("../assets/adoreka-ui-enterprise.css");

/// Control height density mode emitted via `data-density`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiDensity {
    /// Default enterprise density (`42px` controls).
    #[default]
    Comfortable,
    /// High-density compact mode (`34px` controls).
    Compact,
}

impl UiDensity {
    /// Returns the canonical lowercase density token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Comfortable => "comfortable",
            Self::Compact => "compact",
        }
    }
}

/// Injects layered Adoreka design-system stylesheets using inline `<style>` tags.
///
/// Works identically across SSR, `wasm32`, and native Blitz without `document::eval`.
#[component]
pub fn AdorekaStyles(
    /// Includes enterprise shell/composite rules alongside core styles when `true`.
    #[props(default = true)]
    include_enterprise: bool,
) -> Element {
    rsx! {
        style { "data-adoreka-layer": "tokens", {TOKENS_CSS} }
        style { "data-adoreka-layer": "core", {CORE_CSS} }
        style { "data-adoreka-layer": "navigation", {NAVIGATION_CSS} }
        style { "data-adoreka-layer": "data", {DATA_CSS} }
        if include_enterprise {
            style { "data-adoreka-layer": "enterprise", {ENTERPRISE_CSS} }
        }
    }
}

/// Scopes `data-theme` and `data-density` tokens over a descendant UI subtree.
#[component]
pub fn AdorekaTheme(
    /// Active color scheme (`light`, `dark`, or `system`).
    #[props(default)]
    theme: ThemeMode,
    /// Control height density mode.
    #[props(default)]
    density: UiDensity,
    /// Additional attributes forwarded to the theme wrapper element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Descendant UI content.
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "adoreka-theme",
            "data-theme": theme.as_str(),
            "data-density": density.as_str(),
            ..attributes,
            {children}
        }
    }
}
