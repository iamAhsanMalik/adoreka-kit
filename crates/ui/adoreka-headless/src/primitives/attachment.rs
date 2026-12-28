//! Accessible file attachment list primitives (`role="list"`, upload progress, remove action).

use dioxus::prelude::*;

use crate::core::merge_attributes;

/// Upload or readiness state emitted as `data-status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AttachmentStatus {
    /// Queued locally.
    #[default]
    Pending,
    /// Upload in progress.
    Uploading,
    /// Successfully uploaded and ready.
    Ready,
    /// Upload failed.
    Error,
}

impl AttachmentStatus {
    /// Returns the `data-status` attribute token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Uploading => "uploading",
            Self::Ready => "ready",
            Self::Error => "error",
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Accessible list label.
    #[props(default = "Attachments".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] elements.
    pub children: Element,
}

/// Container listing attached files (`role="list"`).
#[component]
pub fn List(props: ListProps) -> Element {
    rsx! {
        div {
            role: "list",
            aria_label: "{props.aria_label}",
            "data-slot": "attachment-list",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Current attachment state.
    #[props(default)]
    pub status: AttachmentStatus,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Preview`], [`Name`], [`Meta`], [`Progress`], and [`Remove`] elements.
    pub children: Element,
}

/// Individual file attachment row (`role="listitem"`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    rsx! {
        div {
            role: "listitem",
            "data-slot": "attachment-item",
            "data-status": props.status.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Preview`].
#[derive(Props, Clone, PartialEq)]
pub struct PreviewProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Thumbnail or file-type icon content.
    pub children: Element,
}

/// Thumbnail or icon preview slot.
#[component]
pub fn Preview(props: PreviewProps) -> Element {
    rsx! { div { "data-slot": "attachment-preview", ..props.attributes, {props.children} } }
}

/// Props for [`Name`].
#[derive(Props, Clone, PartialEq)]
pub struct NameProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// File name text.
    pub children: Element,
}

/// File name text slot.
#[component]
pub fn Name(props: NameProps) -> Element {
    rsx! { span { "data-slot": "attachment-name", ..props.attributes, {props.children} } }
}

/// Props for [`Meta`].
#[derive(Props, Clone, PartialEq)]
pub struct MetaProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Metadata text such as size or MIME type.
    pub children: Element,
}

/// Supporting file metadata slot.
#[component]
pub fn Meta(props: MetaProps) -> Element {
    rsx! { span { "data-slot": "attachment-meta", ..props.attributes, {props.children} } }
}

/// Props for [`Progress`].
#[derive(Props, Clone, PartialEq)]
pub struct ProgressProps {
    /// Upload percentage (`0..=100`).
    pub value: f64,
    /// Accessible label for the progress bar.
    #[props(default = "Upload progress".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Upload progress bar (`role="progressbar"`).
#[component]
pub fn Progress(props: ProgressProps) -> Element {
    let pct = if props.value.is_finite() { props.value.clamp(0.0, 100.0) } else { 0.0 };
    let base_attrs = vec![Attribute::new("aria-label", props.aria_label, None, false)];
    let merged = merge_attributes(vec![base_attrs, props.attributes]);
    rsx! {
        div {
            role: "progressbar",
            aria_valuemin: "0",
            aria_valuemax: "100",
            aria_valuenow: "{pct:.0}",
            "data-slot": "attachment-progress",
            ..merged,
            div { style: "width: {pct:.1}%;" }
        }
    }
}

/// Props for [`Remove`].
#[derive(Props, Clone, PartialEq)]
pub struct RemoveProps {
    /// Accessible button label.
    #[props(default = "Remove attachment".to_string())]
    pub aria_label: String,
    /// Callback fired when clicked.
    #[props(default)]
    pub on_remove: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Native remove button for an attachment item.
#[component]
pub fn Remove(props: RemoveProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-slot": "attachment-remove",
            onclick: move |_| props.on_remove.call(()),
            ..props.attributes,
            {props.children}
        }
    }
}
