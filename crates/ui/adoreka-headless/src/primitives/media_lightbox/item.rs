//! Data types and builders for [`super::MediaLightbox`].

/// Supported preview modality for a [`LightboxItem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LightboxMediaKind {
    /// Raster or vector image element.
    #[default]
    Image,
    /// HTML5 video player element.
    Video,
    /// HTML5 audio player element.
    Audio,
    /// Embedded PDF preview reference.
    Pdf,
    /// Archive directory listing.
    Archive,
    /// Plain-text code snippet preview.
    Code,
}

impl LightboxMediaKind {
    /// Returns the canonical lowercase kind token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Pdf => "pdf",
            Self::Archive => "archive",
            Self::Code => "code",
        }
    }
}

/// Media entry displayed inside [`super::MediaLightbox`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightboxItem {
    /// Media rendering modality.
    pub kind: LightboxMediaKind,
    /// Source URL or identifier.
    pub src: String,
    /// Optional header title.
    pub title: Option<String>,
    /// Optional footer caption.
    pub caption: Option<String>,
    /// Accessible image alt description.
    pub alt: Option<String>,
    /// Optional thumbnail image URL.
    pub thumb: Option<String>,
    /// Optional metadata summary (dimensions, size, duration).
    pub meta: Option<String>,
    /// Optional inline plain-text code preview content.
    pub code_preview: Option<String>,
    /// Optional archive entries as `(name, size, is_dir)`.
    pub archive_entries: Vec<(String, String, bool)>,
    /// Optional download href.
    pub download_href: Option<String>,
}

impl LightboxItem {
    fn of(kind: LightboxMediaKind, src: impl Into<String>) -> Self {
        Self {
            kind,
            src: src.into(),
            title: None,
            caption: None,
            alt: None,
            thumb: None,
            meta: None,
            code_preview: None,
            archive_entries: Vec::new(),
            download_href: None,
        }
    }

    /// Creates an image lightbox entry.
    #[must_use]
    pub fn image(src: impl Into<String>) -> Self {
        Self::of(LightboxMediaKind::Image, src)
    }

    /// Creates a video lightbox entry.
    #[must_use]
    pub fn video(src: impl Into<String>) -> Self {
        Self::of(LightboxMediaKind::Video, src)
    }

    /// Creates an audio lightbox entry.
    #[must_use]
    pub fn audio(src: impl Into<String>) -> Self {
        Self::of(LightboxMediaKind::Audio, src)
    }

    /// Creates a PDF lightbox entry.
    #[must_use]
    pub fn pdf(src: impl Into<String>) -> Self {
        Self::of(LightboxMediaKind::Pdf, src)
    }

    /// Creates an archive lightbox entry.
    #[must_use]
    pub fn archive(src: impl Into<String>) -> Self {
        Self::of(LightboxMediaKind::Archive, src)
    }

    /// Creates a code lightbox entry.
    #[must_use]
    pub fn code(src: impl Into<String>) -> Self {
        Self::of(LightboxMediaKind::Code, src)
    }

    /// Sets the item title.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the item caption.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Sets the accessible alt text.
    #[must_use]
    pub fn alt(mut self, alt: impl Into<String>) -> Self {
        self.alt = Some(alt.into());
        self
    }

    /// Sets the thumbnail URL.
    #[must_use]
    pub fn thumb(mut self, thumb: impl Into<String>) -> Self {
        self.thumb = Some(thumb.into());
        self
    }

    /// Sets the metadata label.
    #[must_use]
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Sets the plain-text code preview body.
    #[must_use]
    pub fn code_preview(mut self, code: impl Into<String>) -> Self {
        self.code_preview = Some(code.into());
        self
    }

    /// Sets archive entries as `(name, size, is_dir)`.
    #[must_use]
    pub fn archive_entries(mut self, entries: Vec<(String, String, bool)>) -> Self {
        self.archive_entries = entries;
        self
    }

    /// Sets the download link href.
    #[must_use]
    pub fn download_href(mut self, href: impl Into<String>) -> Self {
        self.download_href = Some(href.into());
        self
    }
}
