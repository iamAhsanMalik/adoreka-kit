//! Types and builder structs for `toast` primitives.

use std::time::Duration;

/// Semantic notification severity emitted as `data-type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastType {
    /// Success confirmation.
    Success,
    /// Error or failure alert (`role="alert"`).
    Error,
    /// Warning notice.
    Warning,
    /// Neutral informational notice.
    #[default]
    Info,
    /// Ongoing background activity.
    Loading,
}

impl ToastType {
    /// Returns the `data-type` attribute string.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::Loading => "loading",
        }
    }
}

/// Visual emphasis style token emitted as `data-variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastVariant {
    /// Standard elevated surface.
    #[default]
    Default,
    /// High-contrast filled surface.
    Solid,
    /// Soft tinted surface.
    Subtle,
}

impl ToastVariant {
    /// Returns the `data-variant` attribute string.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Solid => "solid",
            Self::Subtle => "subtle",
        }
    }
}

/// Viewport placement corner/edge emitted as `data-position`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastPosition {
    /// Top-left corner.
    TopLeft,
    /// Top-center edge.
    TopCenter,
    /// Top-right corner.
    TopRight,
    /// Bottom-left corner.
    BottomLeft,
    /// Bottom-center edge.
    BottomCenter,
    /// Bottom-right corner.
    #[default]
    BottomRight,
}

impl ToastPosition {
    /// Returns the `data-position` attribute string.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::TopLeft => "top-left",
            Self::TopCenter => "top-center",
            Self::TopRight => "top-right",
            Self::BottomLeft => "bottom-left",
            Self::BottomCenter => "bottom-center",
            Self::BottomRight => "bottom-right",
        }
    }
}

/// Immutable snapshot of a single queued toast notification.
#[derive(Debug, Clone, PartialEq)]
pub struct ToastEntry {
    /// Monotonic identifier assigned by [`super::Toasts`].
    pub id: usize,
    /// Short heading text.
    pub title: String,
    /// Optional supporting description.
    pub description: Option<String>,
    /// Semantic severity.
    pub toast_type: ToastType,
    /// Visual variant token.
    pub variant: ToastVariant,
    /// Optional auto-dismiss duration.
    pub duration: Option<Duration>,
    /// Prevents auto-dismissal when `true`.
    pub permanent: bool,
    /// Enables close button rendering when `true`.
    pub dismissible: bool,
}

/// Options builder passed to [`super::Toasts::show`] and severity shortcuts.
#[derive(Debug, Clone, PartialEq)]
pub struct ToastOptions {
    /// Optional supporting description.
    pub description: Option<String>,
    /// Visual variant token.
    pub variant: ToastVariant,
    /// Optional auto-dismiss duration.
    pub duration: Option<Duration>,
    /// Prevents auto-dismissal when `true`.
    pub permanent: bool,
    /// Enables close button when `true`.
    pub dismissible: bool,
}

impl Default for ToastOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl ToastOptions {
    /// Creates default toast options (5s duration, dismissible).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            description: None,
            variant: ToastVariant::Default,
            duration: Some(Duration::from_secs(5)),
            permanent: false,
            dismissible: true,
        }
    }

    /// Sets the description text.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the visual variant.
    #[must_use]
    pub const fn variant(mut self, variant: ToastVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the auto-dismiss duration.
    #[must_use]
    pub const fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Marks the toast permanent (no auto-dismissal).
    #[must_use]
    pub const fn permanent(mut self, permanent: bool) -> Self {
        self.permanent = permanent;
        self
    }

    /// Sets whether the user can dismiss the toast manually.
    #[must_use]
    pub const fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }
}

/// Partial update patch passed to [`super::Toasts::update`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToastUpdate {
    /// Optional replacement title.
    pub title: Option<String>,
    /// Optional replacement description.
    pub description: Option<String>,
    /// Optional replacement severity.
    pub toast_type: Option<ToastType>,
    /// Optional replacement visual variant.
    pub variant: Option<ToastVariant>,
}

impl ToastUpdate {
    /// Creates an empty patch.
    #[must_use]
    pub const fn new() -> Self {
        Self { title: None, description: None, toast_type: None, variant: None }
    }

    /// Replaces the toast title.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Replaces the toast description.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Replaces the toast severity.
    #[must_use]
    pub const fn toast_type(mut self, toast_type: ToastType) -> Self {
        self.toast_type = Some(toast_type);
        self
    }

    /// Replaces the visual variant.
    #[must_use]
    pub const fn variant(mut self, variant: ToastVariant) -> Self {
        self.variant = Some(variant);
        self
    }
}
