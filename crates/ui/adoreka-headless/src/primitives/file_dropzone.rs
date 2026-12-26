//! Headless file-dropzone primitive with native file input and accessible file list.

use dioxus::html::{FileData, HasFileData};
use dioxus::prelude::*;

use crate::core::{data_flag, use_unique_id};

/// Upload lifecycle state for an entry displayed inside [`FileDropzone`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DropzoneFileStatus {
    /// Waiting to start uploading.
    #[default]
    Queued,
    /// Upload currently in progress.
    Uploading,
    /// Upload completed successfully.
    Uploaded,
    /// Upload failed.
    Error,
}

impl DropzoneFileStatus {
    /// Returns the human-readable status text.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Uploading => "Uploading",
            Self::Uploaded => "Uploaded",
            Self::Error => "Error",
        }
    }

    /// Returns the canonical lowercase status token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Uploading => "uploading",
            Self::Uploaded => "uploaded",
            Self::Error => "error",
        }
    }
}

/// Metadata for a selected file rendered inside [`FileDropzone`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropzoneFile {
    /// File name displayed to the user.
    pub name: String,
    /// Optional formatted file size string (for example `"1.4 MB"`).
    pub size_label: Option<String>,
    /// Current upload lifecycle state.
    pub status: DropzoneFileStatus,
}

impl DropzoneFile {
    /// Creates a new queued file entry.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), size_label: None, status: DropzoneFileStatus::Queued }
    }

    /// Sets the formatted file size label.
    #[must_use]
    pub fn size_label(mut self, label: impl Into<String>) -> Self {
        self.size_label = Some(label.into());
        self
    }

    /// Sets the file upload status.
    #[must_use]
    pub const fn status(mut self, status: DropzoneFileStatus) -> Self {
        self.status = status;
        self
    }
}

/// Accessible drag-and-drop file picker backed by a native `<label>` and `<input type="file">`.
#[component]
pub fn FileDropzone(
    /// Optional explicit id for the underlying file `<input>`.
    #[props(default)]
    id: Option<String>,
    /// Comma-separated MIME types or extensions accepted by the picker.
    #[props(default)]
    accept: Option<String>,
    /// Allows picking multiple files when `true`.
    #[props(default = true)]
    multiple: bool,
    /// Disables picking and drag-over interactions when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Primary instructional headline inside the dropzone.
    #[props(default = "Drop files here or click to browse".to_owned())]
    title: String,
    /// Optional format/size guidance text.
    #[props(default)]
    hint: Option<String>,
    /// Currently selected or uploaded file entries.
    #[props(default)]
    files: Vec<DropzoneFile>,
    /// Invoked with selected file names when chosen via input or drop.
    #[props(default)]
    on_files_selected: Option<EventHandler<Vec<String>>>,
    /// Invoked with the zero-based index when a file's remove button is clicked.
    #[props(default)]
    on_remove_file: Option<EventHandler<usize>>,
    /// Additional attributes forwarded to the outer container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut dragging = use_signal(|| false);
    let generated_id = use_unique_id()();
    let input_id = id.unwrap_or(generated_id);

    rsx! {
        div {
            "data-slot": "file-dropzone",
            "data-dragging": data_flag(dragging() && !disabled),
            "data-disabled": data_flag(disabled),
            ..attributes,
            label {
                r#for: input_id.clone(),
                "data-slot": "file-dropzone-target",
                ondragover: move |evt| {
                    evt.prevent_default();
                    if !disabled {
                        dragging.set(true);
                    }
                },
                ondragleave: move |_| dragging.set(false),
                ondrop: move |evt| {
                    evt.prevent_default();
                    dragging.set(false);
                    if disabled {
                        return;
                    }
                    let names: Vec<String> = evt.files().iter().map(FileData::name).collect();
                    if !names.is_empty() && let Some(handler) = on_files_selected {
                        handler.call(names);
                    }
                },
                input {
                    id: input_id,
                    r#type: "file",
                    accept,
                    multiple,
                    disabled,
                    "data-slot": "file-dropzone-input",
                    onchange: move |evt| {
                        if disabled {
                            return;
                        }
                        let names: Vec<String> = evt.files().iter().map(FileData::name).collect();
                        if !names.is_empty() && let Some(handler) = on_files_selected {
                            handler.call(names);
                        }
                    },
                }
                span { "data-slot": "file-dropzone-title", {title} }
                if let Some(hint_text) = hint {
                    span { "data-slot": "file-dropzone-hint", {hint_text} }
                }
            }
            if !files.is_empty() {
                ul {
                    "data-slot": "file-dropzone-list",
                    for (idx, file) in files.into_iter().enumerate() {
                        {
                            let remove_label = format!("Remove {}", file.name);
                            rsx! {
                                li {
                                    key: "{idx}-{file.name}",
                                    "data-slot": "file-dropzone-item",
                                    "data-status": file.status.as_str(),
                                    span { "data-slot": "file-dropzone-name", {file.name} }
                                    if let Some(size) = file.size_label {
                                        span { "data-slot": "file-dropzone-size", {size} }
                                    }
                                    span {
                                        "data-slot": "file-dropzone-status",
                                        {file.status.label()}
                                    }
                                    if let Some(handler) = on_remove_file {
                                        button {
                                            r#type: "button",
                                            disabled,
                                            "data-slot": "file-dropzone-remove",
                                            "aria-label": remove_label,
                                            onclick: move |_| handler.call(idx),
                                            "×"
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
}
