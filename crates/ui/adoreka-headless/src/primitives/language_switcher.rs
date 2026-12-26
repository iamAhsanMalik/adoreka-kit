//! Headless searchable language-switcher listbox primitive.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_unique_id};

/// Language option rendered inside [`LanguageSwitcher`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageOption {
    /// BCP 47 language code (for example `"en"` or `"ur"`).
    pub code: String,
    /// Localized English or UI display name.
    pub label: String,
    /// Endonym in the target language.
    pub native_label: String,
    /// Marks right-to-left scripts when `true`.
    pub rtl: bool,
}

impl LanguageOption {
    /// Creates a left-to-right language option.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        label: impl Into<String>,
        native_label: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            label: label.into(),
            native_label: native_label.into(),
            rtl: false,
        }
    }

    /// Marks the language as right-to-left when `true`.
    #[must_use]
    pub const fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }
}

/// Returns a curated default list of LTR and RTL languages.
#[must_use]
pub fn default_languages() -> Vec<LanguageOption> {
    vec![
        LanguageOption::new("en", "English", "English"),
        LanguageOption::new("ar", "Arabic", "العربية").rtl(true),
        LanguageOption::new("es", "Spanish", "Español"),
        LanguageOption::new("fr", "French", "Français"),
        LanguageOption::new("de", "German", "Deutsch"),
        LanguageOption::new("ja", "Japanese", "日本語"),
        LanguageOption::new("zh", "Chinese", "中文"),
        LanguageOption::new("ur", "Urdu", "اردو").rtl(true),
    ]
}

/// Filters language options case-insensitively by code, label, or native label.
#[must_use]
pub fn filter_languages(options: &[LanguageOption], query: &str) -> Vec<LanguageOption> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return options.to_vec();
    }
    options
        .iter()
        .filter(|opt| {
            opt.code.to_ascii_lowercase().contains(&needle)
                || opt.label.to_ascii_lowercase().contains(&needle)
                || opt.native_label.to_lowercase().contains(&needle)
        })
        .cloned()
        .collect()
}

/// Accessible searchable language selector with `listbox` popup semantics.
#[component]
pub fn LanguageSwitcher(
    /// Active BCP 47 language code.
    value: String,
    /// Available language choices.
    #[props(default = default_languages())]
    options: Vec<LanguageOption>,
    /// Search input placeholder inside the popup.
    #[props(default = "Search language...".to_owned())]
    search_placeholder: String,
    /// Starts with the popup open when `true`.
    #[props(default = false)]
    default_open: bool,
    /// Monotonic counter used to programmatically re-open the menu.
    #[props(default = 0)]
    open_nonce: u64,
    /// Invoked with the selected [`LanguageOption`].
    #[props(default)]
    on_change: Option<EventHandler<LanguageOption>>,
    /// Additional attributes forwarded to the outer container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut open = use_signal(|| default_open);
    let mut query = use_signal(String::new);
    let mut seen_nonce = use_signal(|| open_nonce);
    if open_nonce != seen_nonce() {
        seen_nonce.set(open_nonce);
        open.set(true);
    }

    let listbox_id = use_unique_id()();
    let active_label = options
        .iter()
        .find(|opt| opt.code == value)
        .map_or_else(|| value.clone(), |opt| opt.native_label.clone());
    let filtered = filter_languages(&options, &query());

    rsx! {
        div {
            "data-slot": "language-switcher",
            "data-open": data_flag(open()),
            onkeydown: move |evt| {
                if evt.key() == Key::Named(NamedKey::Escape) && open() {
                    evt.prevent_default();
                    open.set(false);
                }
            },
            ..attributes,
            button {
                r#type: "button",
                "data-slot": "language-switcher-trigger",
                aria_haspopup: "listbox",
                aria_expanded: aria_bool(open()),
                aria_controls: listbox_id.clone(),
                onclick: move |_| open.set(!open()),
                {active_label}
            }
            if open() {
                div {
                    "data-slot": "language-switcher-popover",
                    input {
                        r#type: "search",
                        value: query(),
                        placeholder: search_placeholder,
                        "aria-label": "Search language",
                        "data-slot": "language-switcher-search",
                        oninput: move |evt| query.set(evt.value()),
                    }
                    div {
                        id: listbox_id.clone(),
                        role: "listbox",
                        "aria-label": "Languages",
                        "data-slot": "language-switcher-list",
                        for opt in filtered {
                            {
                                let selected = opt.code == value;
                                let opt_clone = opt.clone();
                                rsx! {
                                    button {
                                        key: "{opt.code}",
                                        r#type: "button",
                                        role: "option",
                                        aria_selected: aria_bool(selected),
                                        "data-slot": "language-switcher-option",
                                        "data-rtl": data_flag(opt.rtl),
                                        onclick: move |_| {
                                            open.set(false);
                                            query.set(String::new());
                                            if let Some(handler) = on_change {
                                                handler.call(opt_clone.clone());
                                            }
                                        },
                                        span { "data-slot": "language-switcher-native", {opt.native_label} }
                                        span { "data-slot": "language-switcher-label", {opt.label} }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
