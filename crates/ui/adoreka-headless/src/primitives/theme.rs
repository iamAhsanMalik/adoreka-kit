//! Headless theme mode state provider and toggle primitive (`data-theme`).

use dioxus::prelude::*;

use crate::core::use_effect_with_cleanup;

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

/// Computes the target mode when toggling between light and dark based on the resolved theme.
#[must_use]
pub const fn next_light_dark_mode(resolved: ThemeMode) -> ThemeMode {
    match resolved {
        ThemeMode::Dark => ThemeMode::Light,
        ThemeMode::Light | ThemeMode::System => ThemeMode::Dark,
    }
}

const fn resolve_mode(mode: ThemeMode, system_dark: bool) -> ThemeMode {
    match mode {
        ThemeMode::Light => ThemeMode::Light,
        ThemeMode::Dark => ThemeMode::Dark,
        ThemeMode::System => {
            if system_dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn detect_system_prefers_dark() -> bool {
    use wasm_bindgen::{JsCast, JsValue};

    let Some(window) = web_sys::window() else {
        return false;
    };
    let Ok(mm_val) = js_sys::Reflect::get(&window, &JsValue::from_str("matchMedia")) else {
        return false;
    };
    let Ok(mm_fn) = mm_val.dyn_into::<js_sys::Function>() else {
        return false;
    };
    let Ok(mql) = mm_fn.call1(&window, &JsValue::from_str("(prefers-color-scheme: dark)")) else {
        return false;
    };
    js_sys::Reflect::get(&mql, &JsValue::from_str("matches"))
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
const fn detect_system_prefers_dark() -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
fn watch_system_color_scheme(mut on_change: impl FnMut(bool) + 'static) -> impl FnOnce() + 'static {
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};

    type EventListenerPair = (web_sys::EventTarget, Closure<dyn FnMut(web_sys::Event)>);

    let cleanup = (|| -> Option<EventListenerPair> {
        let window = web_sys::window()?;
        let mm_fn = js_sys::Reflect::get(&window, &JsValue::from_str("matchMedia"))
            .ok()?
            .dyn_into::<js_sys::Function>()
            .ok()?;
        let mql = mm_fn.call1(&window, &JsValue::from_str("(prefers-color-scheme: dark)")).ok()?;
        let target = mql.clone().dyn_into::<web_sys::EventTarget>().ok()?;
        let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
            let dark = js_sys::Reflect::get(&mql, &JsValue::from_str("matches"))
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            on_change(dark);
        });
        target.add_event_listener_with_callback("change", closure.as_ref().unchecked_ref()).ok()?;
        Some((target, closure))
    })();

    move || {
        if let Some((target, closure)) = cleanup {
            let _ = target
                .remove_event_listener_with_callback("change", closure.as_ref().unchecked_ref());
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn watch_system_color_scheme(_on_change: impl FnMut(bool) + 'static) -> impl FnOnce() + 'static {
    || {}
}

/// Reactive theme context returned by [`use_theme`].
#[derive(Clone, Copy)]
pub struct ThemeContext {
    /// Current theme mode signal.
    pub mode: Signal<ThemeMode>,
    /// Effective color scheme (`Light` or `Dark`) with [`ThemeMode::System`] resolved.
    pub resolved_mode: Memo<ThemeMode>,
    controlled: Memo<bool>,
    on_mode_change: Signal<Callback<ThemeMode>>,
}

impl ThemeContext {
    /// Requests a transition to `next`, mutating internal state only when uncontrolled.
    pub fn set_mode(&mut self, next: ThemeMode) {
        if !*self.controlled.peek() {
            self.mode.set(next);
        }
        self.on_mode_change.peek().call(next);
    }

    /// Toggles directly between [`ThemeMode::Light`] and [`ThemeMode::Dark`].
    ///
    /// Branches on [`Self::resolved_mode`] so toggling from [`ThemeMode::System`] switches away
    /// from the currently active OS color scheme.
    pub fn toggle_light_dark(&mut self) {
        let next = next_light_dark_mode(*self.resolved_mode.peek());
        self.set_mode(next);
    }
}

/// Returns the enclosing [`ThemeContext`] from context.
pub fn use_theme() -> ThemeContext {
    use_context::<ThemeContext>()
}

/// Props for [`Provider`].
#[derive(Props, Clone, PartialEq)]
pub struct ProviderProps {
    /// Initial theme mode when uncontrolled.
    #[props(default)]
    pub default_mode: ThemeMode,
    /// Optional controlled theme mode override.
    #[props(default)]
    pub mode: ReadSignal<Option<ThemeMode>>,
    /// Callback invoked when a descendant control requests a mode change.
    #[props(default)]
    pub on_mode_change: Callback<ThemeMode>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Descendant application subtree.
    pub children: Element,
}

/// Provides [`ThemeContext`] and emits `data-theme` and `data-resolved-theme` on its wrapper.
#[component]
pub fn Provider(props: ProviderProps) -> Element {
    let mut mode = use_signal(|| (props.mode)().unwrap_or(props.default_mode));
    let controlled = use_memo(move || (props.mode)().is_some());
    use_effect(move || {
        if let Some(next) = (props.mode)()
            && *mode.peek() != next
        {
            mode.set(next);
        }
    });
    let mut system_dark = use_signal(detect_system_prefers_dark);
    use_effect_with_cleanup(move || {
        watch_system_color_scheme(move |dark| {
            if system_dark.try_peek().is_ok_and(|cur| *cur != dark)
                && let Ok(mut slot) = system_dark.try_write()
            {
                *slot = dark;
            }
        })
    });
    let resolved_mode = use_memo(move || {
        let active = (props.mode)().unwrap_or_else(|| *mode.read());
        resolve_mode(active, *system_dark.read())
    });
    let on_mode_change_prop = props.on_mode_change;
    let mut on_mode_change = use_signal(|| on_mode_change_prop);
    use_effect(use_reactive!(|(on_mode_change_prop,)| {
        if *on_mode_change.peek() != on_mode_change_prop {
            on_mode_change.set(on_mode_change_prop);
        }
    }));

    use_context_provider(|| ThemeContext { mode, resolved_mode, controlled, on_mode_change });

    let active_mode = (props.mode)().unwrap_or_else(|| *mode.read());
    let resolved = resolve_mode(active_mode, *system_dark.read());
    rsx! {
        div {
            "data-slot": "theme-provider",
            "data-theme": active_mode.as_str(),
            "data-resolved-theme": resolved.as_str(),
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
                    ctx.set_mode(next);
                } else {
                    ctx.toggle_light_dark();
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
