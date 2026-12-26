//! Searchable documentation version options for `dx-docs-kit`.

use dx_docs_kit::prelude::*;

/// Default active release id shown in the documentation shell version switcher.
pub const DEFAULT_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

/// Release versions exposed in the searchable `dx-docs-kit` version switcher.
pub const VERSIONS: &[VersionOption] = &[
    VersionOption {
        id: DEFAULT_VERSION,
        label: DEFAULT_VERSION,
        badge: Some("Latest"),
    },
    VersionOption {
        id: "next",
        label: "main (next)",
        badge: Some("Preview"),
    },
];
