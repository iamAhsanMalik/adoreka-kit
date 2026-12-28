//! Headless searchable language-switcher listbox primitive.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    aria_bool, data_flag, dom, use_escape_layer, use_outside_dismiss_when, use_unique_id,
};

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
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return options.to_vec();
    }
    options
        .iter()
        .filter(|opt| {
            opt.code.to_lowercase().contains(&needle)
                || opt.label.to_lowercase().contains(&needle)
                || opt.native_label.to_lowercase().contains(&needle)
        })
        .cloned()
        .collect()
}

fn option_dom_id(listbox_id: &str, idx: usize) -> String {
    format!("{listbox_id}-opt-{idx}")
}

fn handle_switcher_keydown(
    evt: &KeyboardEvent,
    mut open: Signal<bool>,
    mut active_index: Signal<usize>,
    count: usize,
    trigger_id: &str,
    listbox_id: &str,
) {
    if !*open.peek() {
        return;
    }
    match evt.key() {
        Key::Named(NamedKey::Escape) => {
            evt.prevent_default();
            open.set(false);
            dom::focus_element_by_id(trigger_id);
        }
        Key::Named(NamedKey::ArrowDown) if count > 0 => {
            evt.prevent_default();
            let next = active_index.peek().saturating_add(1) % count;
            active_index.set(next);
            dom::focus_element_by_id(&option_dom_id(listbox_id, next));
        }
        Key::Named(NamedKey::ArrowUp) if count > 0 => {
            evt.prevent_default();
            let cur = *active_index.peek();
            let next = if cur == 0 { count.saturating_sub(1) } else { cur.saturating_sub(1) };
            active_index.set(next);
            dom::focus_element_by_id(&option_dom_id(listbox_id, next));
        }
        Key::Named(NamedKey::Home) if count > 0 => {
            evt.prevent_default();
            active_index.set(0);
            dom::focus_element_by_id(&option_dom_id(listbox_id, 0));
        }
        Key::Named(NamedKey::End) if count > 0 => {
            evt.prevent_default();
            let last = count.saturating_sub(1);
            active_index.set(last);
            dom::focus_element_by_id(&option_dom_id(listbox_id, last));
        }
        _ => {}
    }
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
    let mut active_index = use_signal(|| 0usize);
    let mut seen_nonce = use_signal(|| open_nonce);
    let root_id = use_unique_id();
    let listbox_id_sig = use_unique_id();
    use_sync_explicit_id(root_id, &attributes);

    use_effect(use_reactive!(|(open_nonce,)| {
        if open_nonce != *seen_nonce.peek() {
            seen_nonce.set(open_nonce);
            open.set(true);
        }
    }));

    let trigger_id = format!("{}-trigger", root_id.read());
    let listbox_id = listbox_id_sig.read().clone();
    let trigger_id_esc = trigger_id.clone();
    use_escape_layer(open, move || {
        open.set(false);
        dom::focus_element_by_id(&trigger_id_esc);
    });
    use_outside_dismiss_when(root_id, open, move || open.set(false));

    let active_label = options
        .iter()
        .find(|opt| opt.code == value)
        .map_or_else(|| value.clone(), |opt| opt.native_label.clone());
    let filtered = filter_languages(&options, &query());
    let filtered_len = filtered.len();
    let (trigger_id_key, listbox_id_key) = (trigger_id.clone(), listbox_id.clone());

    rsx! {
        div {
            id: "{root_id}",
            "data-slot": "language-switcher",
            "data-open": data_flag(open()),
            onkeydown: move |evt| {
                handle_switcher_keydown(
                    &evt,
                    open,
                    active_index,
                    filtered_len,
                    &trigger_id_key,
                    &listbox_id_key,
                );
            },
            ..attributes,
            button {
                id: "{trigger_id}",
                r#type: "button",
                "data-slot": "language-switcher-trigger",
                aria_haspopup: "listbox",
                aria_expanded: aria_bool(open()),
                aria_controls: listbox_id.clone(),
                onclick: move |_| {
                    active_index.set(0);
                    open.set(!open());
                },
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
                        oninput: move |evt| {
                            active_index.set(0);
                            query.set(evt.value());
                        },
                    }
                    div {
                        id: listbox_id.clone(),
                        role: "listbox",
                        "aria-label": "Languages",
                        "data-slot": "language-switcher-list",
                        for (idx, opt) in filtered.into_iter().enumerate() {
                            {
                                let selected = opt.code == value;
                                let opt_id = option_dom_id(&listbox_id, idx);
                                let opt_clone = opt.clone();
                                rsx! {
                                    button {
                                        key: "{opt.code}",
                                        id: "{opt_id}",
                                        r#type: "button",
                                        role: "option",
                                        lang: "{opt.code}",
                                        aria_selected: aria_bool(selected),
                                        "data-slot": "language-switcher-option",
                                        "data-rtl": data_flag(opt.rtl),
                                        onfocus: move |_| active_index.set(idx),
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
