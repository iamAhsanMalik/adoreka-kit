//! Headless searchable language-switcher listbox primitive.

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    aria_bool, data_flag, dom, merge_attributes, use_escape_layer, use_outside_dismiss_when,
    use_unique_id,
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

fn restore_trigger_focus(
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    root_id: Signal<String>,
) {
    let mounted = trigger_mounted.try_peek().ok().and_then(|g| g.clone());
    let tid = root_id.try_peek().ok().map(|s| format!("{s}-trigger")).unwrap_or_default();
    dom::focus_mounted(mounted, &tid);
}

#[derive(Clone, Copy)]
struct SwitcherKeyState {
    open: Signal<bool>,
    active_index: Signal<Option<usize>>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    root_id: Signal<String>,
}

fn handle_switcher_keydown(
    evt: &KeyboardEvent,
    mut state: SwitcherKeyState,
    count: usize,
    listbox_id: &str,
) {
    if !*state.open.peek() {
        return;
    }
    match evt.key() {
        #[cfg(not(target_arch = "wasm32"))]
        Key::Named(NamedKey::Escape) => {
            evt.prevent_default();
            state.open.set(false);
            state.active_index.set(None);
            restore_trigger_focus(state.trigger_mounted, state.root_id);
        }
        Key::Named(NamedKey::ArrowDown) if count > 0 => {
            evt.prevent_default();
            let next = state.active_index.peek().map_or(0, |cur| cur.saturating_add(1) % count);
            state.active_index.set(Some(next));
            dom::focus_element_by_id(&option_dom_id(listbox_id, next));
        }
        Key::Named(NamedKey::ArrowUp) if count > 0 => {
            evt.prevent_default();
            let last = count.saturating_sub(1);
            let next = state
                .active_index
                .peek()
                .map_or(last, |cur| if cur == 0 { last } else { cur.saturating_sub(1) });
            state.active_index.set(Some(next));
            dom::focus_element_by_id(&option_dom_id(listbox_id, next));
        }
        Key::Named(NamedKey::Home) if count > 0 => {
            evt.prevent_default();
            state.active_index.set(Some(0));
            dom::focus_element_by_id(&option_dom_id(listbox_id, 0));
        }
        Key::Named(NamedKey::End) if count > 0 => {
            evt.prevent_default();
            let last = count.saturating_sub(1);
            state.active_index.set(Some(last));
            dom::focus_element_by_id(&option_dom_id(listbox_id, last));
        }
        _ => {
            #[cfg(target_arch = "wasm32")]
            let _ = (state.trigger_mounted, state.root_id);
        }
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
    let mut active_index = use_signal(|| None::<usize>);
    let mut seen_nonce = use_signal(|| open_nonce);
    let root_id = use_unique_id();
    let listbox_id_sig = use_unique_id();
    let trigger_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    use_sync_explicit_id(root_id, &attributes);

    use_effect(use_reactive!(|(open_nonce,)| {
        if open_nonce != *seen_nonce.peek() {
            seen_nonce.set(open_nonce);
            active_index.set(None);
            open.set(true);
        }
    }));

    let rid = root_id.read().clone();
    let trigger_id = format!("{rid}-trigger");
    let listbox_id = listbox_id_sig.read().clone();
    use_escape_layer(open, move || {
        open.set(false);
        active_index.set(None);
        restore_trigger_focus(trigger_mounted, root_id);
    });
    use_outside_dismiss_when(root_id, open, move || {
        open.set(false);
        active_index.set(None);
    });

    let active_label = options
        .iter()
        .find(|opt| opt.code == value)
        .map_or_else(|| value.clone(), |opt| opt.native_label.clone());
    let filtered = filter_languages(&options, &query());
    let filtered_len = filtered.len();
    let tab_stop = active_index().filter(|&i| i < filtered_len).unwrap_or(0);
    let listbox_id_key = listbox_id.clone();
    let key_state = SwitcherKeyState { open, active_index, trigger_mounted, root_id };
    let controls_id = open().then_some(listbox_id.clone());
    let merged = merge_attributes(vec![vec![Attribute::new("id", rid, None, false)], attributes]);

    rsx! {
        div {
            "data-slot": "language-switcher",
            "data-open": data_flag(open()),
            onkeydown: move |evt| {
                handle_switcher_keydown(&evt, key_state, filtered_len, &listbox_id_key);
            },
            ..merged,
            button {
                id: "{trigger_id}",
                r#type: "button",
                "data-slot": "language-switcher-trigger",
                aria_haspopup: "listbox",
                aria_expanded: aria_bool(open()),
                aria_controls: controls_id,
                onmounted: move |evt| {
                    let mut tm = trigger_mounted;
                    tm.set(Some(evt.data()));
                },
                onclick: move |_| {
                    let next_open = !*open.peek();
                    if next_open {
                        active_index.set(None);
                    }
                    open.set(next_open);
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
                            active_index.set(None);
                            query.set(evt.value());
                        },
                        onkeydown: move |evt| {
                            if matches!(evt.key(), Key::Named(NamedKey::Home | NamedKey::End)) {
                                evt.stop_propagation();
                            }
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
                                render_language_option(
                                    idx,
                                    opt,
                                    selected,
                                    idx == tab_stop,
                                    &listbox_id,
                                    key_state,
                                    query,
                                    on_change,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

fn render_language_option(
    idx: usize,
    opt: LanguageOption,
    selected: bool,
    is_tab_stop: bool,
    listbox_id: &str,
    mut state: SwitcherKeyState,
    mut query: Signal<String>,
    on_change: Option<EventHandler<LanguageOption>>,
) -> Element {
    let opt_id = option_dom_id(listbox_id, idx);
    let opt_clone = opt.clone();
    rsx! {
        button {
            key: "{opt.code}",
            id: "{opt_id}",
            r#type: "button",
            role: "option",
            lang: "{opt.code}",
            aria_selected: aria_bool(selected),
            tabindex: if is_tab_stop { "0" } else { "-1" },
            "data-slot": "language-switcher-option",
            "data-rtl": data_flag(opt.rtl),
            onfocus: move |_| state.active_index.set(Some(idx)),
            onclick: move |_| {
                state.open.set(false);
                state.active_index.set(None);
                query.set(String::new());
                restore_trigger_focus(state.trigger_mounted, state.root_id);
                if let Some(handler) = on_change {
                    handler.call(opt_clone.clone());
                }
            },
            span { "data-slot": "language-switcher-native", {opt.native_label} }
            span { "data-slot": "language-switcher-label", {opt.label} }
        }
    }
}
