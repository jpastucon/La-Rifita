//! Community prizes module.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrizeStatus {
    Requested,
    Committed,
    Received,
    Delivered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrizeCategory {
    Technology,
    Home,
    Gastronomy,
    Services,
    Experiences,
    Other,
}

/// A prize offered for a raffle. In modality D only donated movable goods
/// are allowed — never cash, real estate, or vehicles.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prize {
    pub name: String,
    pub description: String,
    pub category: PrizeCategory,
    pub status: PrizeStatus,
    pub declared_value_clp: Option<u32>,
    pub donor_alias: Option<String>,
}
