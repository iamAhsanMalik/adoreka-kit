//! Datasets for the Data Grid documentation pages.

pub mod api_parts;
pub mod api_tokens;
pub mod snippets;

use std::rc::Rc;

pub use api_parts::{GRID_PARTS, GRID_PROPS};
pub use api_tokens::{GRID_CSS_TOKENS, GRID_DATA_ATTRS, GRID_KEYS};

/// Sample `SaaS` team member row for the interactive Data Grid stage.
#[derive(Clone, PartialEq)]
pub struct TeamMember {
    /// Stable numeric identifier.
    pub id: u32,
    /// Display name (inline-editable in the demo).
    pub name: String,
    /// Job role.
    pub role: String,
    /// Owning department.
    pub department: String,
    /// Annual recurring revenue owned in thousands of dollars.
    pub arr_k: f64,
    /// Account status label.
    pub status: String,
}

/// Returns 8 sample team rows (2 pages at `page_size = 4`).
pub fn team_rows() -> Vec<TeamMember> {
    vec![
        member(1, "Alice Chen", "Staff Designer", "Design", 180.0, "Active"),
        member(2, "Bilal Tariq", "Principal Engineer", "Platform", 420.0, "Active"),
        member(3, "Clara Gomez", "Solutions Architect", "Sales", 310.0, "Active"),
        member(4, "Devon Brooks", "Product Manager", "Core", 265.0, "Review"),
        member(5, "Elena Novak", "Security Lead", "Platform", 390.0, "Active"),
        member(6, "Fiona Patel", "Enterprise AE", "Sales", 540.0, "Active"),
        member(7, "Gavin Reid", "Data Analyst", "Operations", 145.0, "Paused"),
        member(8, "Hana Sato", "Frontend Engineer", "Design", 215.0, "Active"),
    ]
}

fn member(id: u32, name: &str, role: &str, dept: &str, arr_k: f64, status: &str) -> TeamMember {
    TeamMember {
        id,
        name: name.into(),
        role: role.into(),
        department: dept.into(),
        arr_k,
        status: status.into(),
    }
}

/// Synthetic order row powering the 10K-row virtualization stage.
#[derive(Clone, PartialEq)]
pub struct VirtualOrder {
    /// Stable numeric identifier.
    pub id: usize,
    /// Order reference code (e.g. `ORD-00042`).
    pub order_code: String,
    /// Customer organization name.
    pub customer: String,
    /// Billing region.
    pub region: String,
    /// Invoice amount in USD.
    pub amount: f64,
    /// Fulfillment status.
    pub status: String,
}

/// Deterministically generates `count` synthetic orders for virtualization benchmarks.
pub fn generate_orders(count: usize) -> Rc<[VirtualOrder]> {
    const CUSTOMERS: &[&str] = &[
        "Northstar Health",
        "Meridian Cloud",
        "Helios Retail",
        "Kestrel Logistics",
        "Stratos FinTech",
        "Verve Systems",
    ];
    const REGIONS: &[&str] = &["APAC", "EMEA", "NA-East", "NA-West", "LATAM"];
    const STATUSES: &[&str] = &["Paid", "Processing", "Pending", "Settled"];

    (0..count)
        .map(|i| VirtualOrder {
            id: i.saturating_add(1),
            order_code: format!("ORD-{:05}", i.saturating_add(1)),
            customer: CUSTOMERS.get(i % CUSTOMERS.len()).copied().unwrap_or_default().to_string(),
            region: REGIONS.get((i / 3) % REGIONS.len()).copied().unwrap_or_default().to_string(),
            amount: 120.0 + f64::from(u32::try_from((i.saturating_mul(37)) % 1900).unwrap_or(0)),
            status: STATUSES.get((i / 2) % STATUSES.len()).copied().unwrap_or_default().to_string(),
        })
        .collect()
}
