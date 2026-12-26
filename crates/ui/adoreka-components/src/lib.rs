//! Opt-in layered design-system styling and enterprise UI components for Dioxus 0.8.
//!
//! All stylesheets live strictly inside `@layer adoreka.tokens, adoreka.components;` with
//! zero `!important` rules and `@supports` guards for Dioxus Blitz compatibility.
//! Consumers opting for headless-only builds can use [`adoreka_headless`] directly with
//! zero CSS overhead.

#![forbid(unsafe_code)]

pub mod badge;
pub mod button;
pub mod card;
pub mod input;
pub mod theme;

#[cfg(feature = "charts")]
pub use adoreka_charts;
#[cfg(feature = "data-grid")]
pub use adoreka_grid;
pub use adoreka_headless;

pub use badge::{Badge, BadgeSize, BadgeVariant};
pub use button::{Button, ButtonSize, ButtonVariant, IconButton};
pub use card::{
    Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, CardVariant,
};
pub use input::{Input, InputSize, Textarea};
pub use theme::{
    AdorekaStyles, AdorekaTheme, CORE_CSS, DATA_CSS, ENTERPRISE_CSS, NAVIGATION_CSS, TOKENS_CSS,
    UiDensity,
};

/// Non-colliding prelude for `adoreka-components` styled UI primitives.
pub mod prelude {
    pub use crate::badge::{Badge, BadgeSize, BadgeVariant};
    pub use crate::button::{Button, ButtonSize, ButtonVariant, IconButton};
    pub use crate::card::{
        Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, CardVariant,
    };
    pub use crate::input::{Input, InputSize, Textarea};
    pub use crate::theme::{
        AdorekaStyles, AdorekaTheme, CORE_CSS, DATA_CSS, ENTERPRISE_CSS, NAVIGATION_CSS,
        TOKENS_CSS, UiDensity,
    };
}
