//! Toast queue context handle and compound RSX components.

use std::collections::HashMap;

use dioxus::prelude::*;

use super::types::{ToastEntry, ToastOptions, ToastPosition, ToastType, ToastUpdate, ToastVariant};
use crate::core::dom::{self, TimeoutGuard};
use crate::core::{merge_attributes, use_global_keydown_listener, use_unique_id};

/// Reactive handle for pushing, updating, and dismissing toast notifications.
#[derive(Clone, Copy)]
pub struct Toasts {
    items: Signal<Vec<ToastEntry>>,
    next_id: Signal<usize>,
    timers: CopyValue<HashMap<usize, TimeoutGuard>>,
}

impl Toasts {
    /// Enqueues a new toast and returns its unique identifier.
    pub fn show(&mut self, title: String, toast_type: ToastType, options: ToastOptions) -> usize {
        let id = *self.next_id.read();
        self.next_id.set(id + 1);
        let duration = options.duration;
        let permanent = options.permanent;
        self.items.write().push(ToastEntry {
            id,
            title,
            description: options.description,
            toast_type,
            variant: options.variant,
            duration,
            permanent,
            dismissible: options.dismissible,
        });
        if !permanent
            && let Some(dur) = duration
            && let Ok(ms) = u32::try_from(dur.as_millis())
            && ms > 0
        {
            let mut items = self.items;
            if let Ok(mut map) = self.timers.try_write() {
                map.retain(|_, g| !g.is_fired());
            }
            if let Some(guard) = dom::schedule_timeout(ms, move || {
                if let Ok(mut list) = items.try_write() {
                    list.retain(|t| t.id != id);
                }
            }) && let Ok(mut map) = self.timers.try_write()
            {
                map.insert(id, guard);
            }
        }
        id
    }

    /// Returns the reactive list signal of currently queued toast entries.
    pub fn items(&self) -> Signal<Vec<ToastEntry>> {
        self.items
    }

    /// Applies a partial [`ToastUpdate`] to an existing toast by `id`.
    pub fn update(&mut self, id: usize, patch: ToastUpdate) {
        if let Some(entry) = self.items.write().iter_mut().find(|t| t.id == id) {
            if let Some(title) = patch.title {
                entry.title = title;
            }
            if let Some(desc) = patch.description {
                entry.description = Some(desc);
            }
            if let Some(kind) = patch.toast_type {
                entry.toast_type = kind;
            }
            if let Some(variant) = patch.variant {
                entry.variant = variant;
            }
        }
    }

    /// Removes the toast matching `id` and cancels its pending auto-dismiss timer.
    pub fn dismiss(&mut self, id: usize) {
        self.timers.write().remove(&id);
        self.items.write().retain(|t| t.id != id);
    }

    /// Clears all queued toasts and cancels all pending timers.
    pub fn dismiss_all(&mut self) {
        self.timers.write().clear();
        self.items.write().clear();
    }

    /// Returns the number of currently active toasts.
    pub fn len(&self) -> usize {
        self.items.read().len()
    }

    /// Returns `true` when zero toasts are queued.
    pub fn is_empty(&self) -> bool {
        self.items.read().is_empty()
    }

    /// Enqueues a success toast.
    pub fn success(&mut self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Success, options)
    }

    /// Enqueues an error toast.
    pub fn error(&mut self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Error, options)
    }

    /// Enqueues a warning toast.
    pub fn warning(&mut self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Warning, options)
    }

    /// Enqueues an informational toast.
    pub fn info(&mut self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Info, options)
    }

    /// Enqueues a loading toast.
    pub fn loading(&mut self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Loading, options)
    }
}

/// Returns the enclosing [`Toasts`] queue handle from context.
pub fn use_toast() -> Toasts {
    use_context::<Toasts>()
}

/// Props for [`Provider`].
#[derive(Props, Clone, PartialEq)]
pub struct ProviderProps {
    /// Viewport placement position.
    #[props(default)]
    pub position: ToastPosition,
    /// Descendant application subtree.
    pub children: Element,
}

/// Provides a [`Toasts`] context queue for descendants.
#[component]
pub fn Provider(props: ProviderProps) -> Element {
    let items = use_signal(Vec::<ToastEntry>::new);
    let next_id = use_signal(|| 1usize);
    let timers = use_hook(|| CopyValue::new(HashMap::new()));
    use_context_provider(|| Toasts { items, next_id, timers });
    rsx! {
        div {
            "data-slot": "toast-provider",
            "data-position": props.position.as_str(),
            {props.children}
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Accessible region label.
    #[props(default = "Notifications".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom toast elements.
    #[props(default)]
    pub children: Element,
}

/// Live region listing queued notifications (`role="region"`, `aria-live="polite"`).
#[component]
pub fn List(props: ListProps) -> Element {
    let mut toasts = use_context::<Toasts>();
    let entries = toasts.items.read().clone();
    let region_id = use_unique_id();
    let count = entries.len();
    use_global_keydown_listener("F6", move || {
        dom::focus_element_by_id(&region_id.peek());
    });
    let rid = region_id.read().clone();
    let merged = merge_attributes(vec![
        vec![
            Attribute::new("id", rid, None, false),
            Attribute::new("style", format!("--toast-count: {count};"), None, false),
        ],
        props.attributes,
    ]);
    rsx! {
        div {
            role: "region",
            tabindex: "-1",
            aria_label: "{props.aria_label}",
            aria_live: "polite",
            "data-slot": "toast-list",
            ..merged,
            for entry in entries {
                Root {
                    key: "{entry.id}",
                    toast_type: entry.toast_type,
                    variant: entry.variant,
                    Title { "{entry.title}" }
                    if let Some(desc) = entry.description {
                        Description { "{desc}" }
                    }
                    if entry.dismissible {
                        Close {
                            on_close: move |()| toasts.dismiss(entry.id),
                            "×"
                        }
                    }
                }
            }
            {props.children}
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Semantic notification severity.
    #[props(default)]
    pub toast_type: ToastType,
    /// Visual emphasis variant.
    #[props(default)]
    pub variant: ToastVariant,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Title`], [`Description`], [`Action()`], and [`Close`] elements.
    pub children: Element,
}

/// Individual toast surface (`role="alert"` for errors, `role="status"` otherwise).
#[component]
pub fn Root(props: RootProps) -> Element {
    let role = if props.toast_type == ToastType::Error { "alert" } else { "status" };
    rsx! {
        div {
            role: role,
            "data-slot": "toast",
            "data-type": props.toast_type.as_str(),
            "data-variant": props.variant.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Heading text.
    pub children: Element,
}

/// Toast heading element.
#[component]
pub fn Title(props: TitleProps) -> Element {
    rsx! { div { "data-slot": "toast-title", ..props.attributes, {props.children} } }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting message text.
    pub children: Element,
}

/// Toast supporting description element.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    rsx! { div { "data-slot": "toast-description", ..props.attributes, {props.children} } }
}

/// Props for [`Action()`].
#[derive(Props, Clone, PartialEq)]
pub struct ActionProps {
    /// Callback invoked on activation.
    #[props(default)]
    pub on_click: Callback<MouseEvent>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Action label.
    pub children: Element,
}

/// Secondary action button inside a toast.
#[component]
pub fn Action(props: ActionProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            "data-slot": "toast-action",
            onclick: move |evt| props.on_click.call(evt),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Close`].
#[derive(Props, Clone, PartialEq)]
pub struct CloseProps {
    /// Accessible button label.
    #[props(default = "Dismiss notification".to_string())]
    pub aria_label: String,
    /// Callback fired when clicked.
    #[props(default)]
    pub on_close: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Close icon/label.
    #[props(default)]
    pub children: Element,
}

/// Button dismissing the toast notification.
#[component]
pub fn Close(props: CloseProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-slot": "toast-close",
            onclick: move |_| props.on_close.call(()),
            ..props.attributes,
            {props.children}
        }
    }
}
