//! Headless vertical activity-timeline primitive.

use dioxus::prelude::*;

/// Semantic tone emitted via `data-tone` on a [`TimelineItem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineTone {
    /// Default neutral event marker.
    #[default]
    Neutral,
    /// Informational event.
    Info,
    /// Successful completion event.
    Success,
    /// Warning event requiring attention.
    Warning,
    /// Failure or error event.
    Danger,
}

impl TimelineTone {
    /// Returns the canonical lowercase tone token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }
}

/// Single event entry displayed inside [`Timeline`].
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineItem {
    /// Stable entry key.
    pub id: String,
    /// Event headline text.
    pub title: String,
    /// Human-readable timestamp or relative age string.
    pub timestamp: String,
    /// Optional detailed event description.
    pub description: Option<String>,
    /// Optional actor/author name.
    pub actor: Option<String>,
    /// Semantic intent tone for the marker.
    pub tone: TimelineTone,
    /// Optional decorative marker icon.
    pub icon: Option<Element>,
}

impl TimelineItem {
    /// Creates a neutral timeline item.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        timestamp: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            timestamp: timestamp.into(),
            description: None,
            actor: None,
            tone: TimelineTone::Neutral,
            icon: None,
        }
    }

    /// Sets the detailed description text.
    #[must_use]
    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Sets the actor/author label.
    #[must_use]
    pub fn actor(mut self, actor: impl Into<String>) -> Self {
        self.actor = Some(actor.into());
        self
    }

    /// Sets the semantic marker tone.
    #[must_use]
    pub const fn tone(mut self, tone: TimelineTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets a decorative marker icon.
    #[must_use]
    pub fn icon(mut self, icon: Element) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Ordered semantic activity timeline rendered as `<ol role="list">`.
#[component]
pub fn Timeline(
    /// Events rendered in order.
    items: Vec<TimelineItem>,
    /// Accessible name describing the timeline.
    #[props(default = "Activity timeline".to_owned())]
    aria_label: String,
    /// Additional attributes forwarded to the `<ol>` container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        ol {
            role: "list",
            "aria-label": aria_label,
            "data-slot": "timeline",
            ..attributes,
            for item in items {
                li {
                    key: "{item.id}",
                    "data-slot": "timeline-item",
                    "data-tone": item.tone.as_str(),
                    span {
                        "data-slot": "timeline-marker",
                        "data-tone": item.tone.as_str(),
                        aria_hidden: "true",
                        if let Some(icon) = item.icon {
                            {icon}
                        }
                    }
                    div {
                        "data-slot": "timeline-content",
                        div {
                            "data-slot": "timeline-header",
                            span { "data-slot": "timeline-title", {item.title} }
                            span { "data-slot": "timeline-timestamp", {item.timestamp} }
                        }
                        if let Some(actor) = item.actor {
                            span { "data-slot": "timeline-actor", {actor} }
                        }
                        if let Some(desc) = item.description {
                            p { "data-slot": "timeline-description", {desc} }
                        }
                    }
                }
            }
        }
    }
}
