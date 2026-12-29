//! Convenient prelude re-exporting all enabled `adoreka-kit` pillars.

pub use crate::{PillarInfo, VERSION, pillars};

#[cfg(any(
    feature = "charts",
    feature = "charts-cartesian",
    feature = "charts-polar",
    feature = "charts-candlestick",
    feature = "charts-canvas",
    feature = "charts-world-map",
    feature = "charts-serde",
))]
pub use crate::charts::prelude::*;

#[cfg(feature = "data-grid")]
pub use crate::data_grid::prelude::*;

#[cfg(any(
    feature = "ui",
    feature = "ui-core",
    feature = "ui-forms",
    feature = "ui-data",
    feature = "ui-media",
    feature = "ui-sound",
    feature = "ui-enterprise",
    feature = "ui-full",
))]
pub use crate::ui::headless::prelude::*;
