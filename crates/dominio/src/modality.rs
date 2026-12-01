//! Raffle modalities and their constraints.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Modality {
    /// Sponsored by an organization (junta de vecinos, club). Low risk.
    A,
    /// Donation with gift tiers, no randomness. Low risk.
    B,
    /// Free entry + separate optional donation. Medium risk.
    C,
    /// Direct sale among acquaintances, unlisted. High risk.
    D,
}

impl Modality {
    pub fn risk_level(&self) -> RiskLevel {
        match self {
            Self::A | Self::B => RiskLevel::Low,
            Self::C => RiskLevel::Medium,
            Self::D => RiskLevel::High,
        }
    }

    pub fn is_publicly_listed(&self) -> bool {
        !matches!(self, Self::D)
    }

    pub fn is_indexed(&self) -> bool {
        !matches!(self, Self::D)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

/// System-wide limits for modality D, adjustable by the superadmin.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModalityDLimits {
    pub max_tickets: u32,
    pub max_ticket_price_clp: u32,
    pub max_active_raffles_per_person: u32,
    pub max_raffles_per_year: u32,
    pub max_duration_days: u32,
    pub accountability_deadline_days: u32,
}

impl Default for ModalityDLimits {
    fn default() -> Self {
        Self {
            max_tickets: 500,
            max_ticket_price_clp: 5_000,
            max_active_raffles_per_person: 1,
            max_raffles_per_year: 2,
            max_duration_days: 60,
            accountability_deadline_days: 30,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modality_d_is_never_listed() {
        assert!(!Modality::D.is_publicly_listed());
        assert!(!Modality::D.is_indexed());
    }

    #[test]
    fn modalities_a_b_c_are_listed() {
        for m in [Modality::A, Modality::B, Modality::C] {
            assert!(m.is_publicly_listed());
            assert!(m.is_indexed());
        }
    }

    #[test]
    fn risk_levels() {
        assert_eq!(Modality::A.risk_level(), RiskLevel::Low);
        assert_eq!(Modality::B.risk_level(), RiskLevel::Low);
        assert_eq!(Modality::C.risk_level(), RiskLevel::Medium);
        assert_eq!(Modality::D.risk_level(), RiskLevel::High);
    }
}
