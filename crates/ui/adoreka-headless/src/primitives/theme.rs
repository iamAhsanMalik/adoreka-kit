//! Headless theme mode state provider and toggle primitive (`data-theme`).

use dioxus::prelude::*;

/// Supported color-scheme modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    /// Light surface palette.
    Light,
    /// Dark surface palette.
    Dark,
    /// Follow OS/browser `prefers-color-scheme`.
    #[default]
    System,
}

impl ThemeMode {
    /// Returns the canonical string token (`"light"`, `"dark"`, `"system"`).
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }

    /// Parses a mode token case-insensitively.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "system" => Some(Self::System),
            _ => None,
        }
    }

    /// Advances to the next mode (`Light` → `Dark` → `System` → `Light`).
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
            Self::System => Self::Light,
        }
    }
}

/// Reactive theme context returned by [`use_theme`].
#[derive(Clone, Copy)]
pub struct ThemeContext {
    /// Current theme mode signal.
    pub mode: Signal<ThemeMode>,
}

impl ThemeContext {
    /// Toggles directly between [`ThemeMode::Light`] and [`ThemeMode::Dark`].
    pub fn toggle_light_dark(&mut self) {
        let next = match *self.mode.read() {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light | ThemeMode::System => ThemeMode::Dark,
        };
        self.mode.set(next);
    }
}

/// Returns the enclosing [`ThemeContext`] from context.
pub fn use_theme() -> ThemeContext {
    use_context::<ThemeContext>()
}

/// Props for [`Provider`].
#[derive(Props, Clone, PartialEq)]
pub struct ProviderProps {
    /// Initial theme mode.
    #[props(default)]
    pub default_mode: ThemeMode,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Descendant application subtree.
    pub children: Element,
}

/// Provides [`ThemeContext`] and emits `data-theme` on its wrapper element.
#[component]
pub fn Provider(props: ProviderProps) -> Element {
    let mode = use_signal(|| props.default_mode);
    use_context_provider(|| ThemeContext { mode });
    let token = mode.read().as_str();
    rsx! {
        div {
            "data-slot": "theme-provider",
            "data-theme": token,
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Toggle`].
#[derive(Props, Clone, PartialEq)]
pub struct ToggleProps {
    /// Cycles through `Light -> Dark -> System` when `true`, else toggles `Light`/`Dark`.
    #[props(default = false)]
    pub cycle: bool,
    /// Accessible button label.
    #[props(default = "Toggle color theme".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Accessible button switching the active [`ThemeMode`].
#[component]
pub fn Toggle(props: ToggleProps) -> Element {
    let mut ctx = use_context::<ThemeContext>();
    let cur = *ctx.mode.read();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-slot": "theme-toggle",
            "data-theme": cur.as_str(),
            onclick: move |_| {
                if props.cycle {
                    let next = (*ctx.mode.read()).next();
                    ctx.mode.set(next);
                } else {
                    ctx.toggle_light_dark();
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
