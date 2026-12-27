//! Opt-in Adoreka Design System layer contract (enabled via `styled` / `*-styled` features).
//!
//! Headless consumers who omit `styled` pay zero bytes for tokens or component stylesheets.

/// Canonical CSS `@layer` cascade order for opt-in Adoreka styling.
pub const LAYER_ORDER: &str = "adoreka.tokens, adoreka.components";

/// CSS layer name for Adoreka design tokens.
pub const TOKENS_LAYER: &str = "adoreka.tokens";

/// CSS layer name for Adoreka styled component rules.
pub const COMPONENTS_LAYER: &str = "adoreka.components";

#[cfg(feature = "charts-styled")]
pub use adoreka_charts::STYLED_CSS as CHARTS_CSS;

#[cfg(feature = "data-grid-styled")]
pub use adoreka_grid::STYLED_CSS as GRID_CSS;

#[cfg(feature = "ui-styled")]
pub use adoreka_components;
#[cfg(feature = "ui-styled")]
pub use adoreka_components::{
    AdorekaStyles, AdorekaTheme, Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant,
    CORE_CSS, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, CardVariant,
    DATA_CSS, ENTERPRISE_CSS, IconButton, Input, InputSize, NAVIGATION_CSS, TOKENS_CSS, Textarea,
    UiDensity,
};
