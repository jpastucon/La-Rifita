//! Raffle entity and state machine.

use serde::{Deserialize, Serialize};

use crate::modality::Modality;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RaffleState {
    Draft,
    UnderReview,
    Scheduled,
    Active,
    ClosingSoon,
    SealedAndWaiting,
    Drawn,
    PrizesDelivered,
    AccountRendered,
    Suspended,
    Challenged,
    Cancelled,
}

impl RaffleState {
    pub fn is_visible_in_portal(&self) -> bool {
        matches!(
            self,
            Self::Scheduled
                | Self::Active
                | Self::ClosingSoon
                | Self::SealedAndWaiting
                | Self::Drawn
                | Self::PrizesDelivered
                | Self::AccountRendered
                | Self::Suspended
                | Self::Challenged
                | Self::Cancelled
        )
    }

    pub fn allows_ticket_sales(&self) -> bool {
        matches!(self, Self::Active | Self::ClosingSoon)
    }

    pub fn is_immutable(&self) -> bool {
        matches!(
            self,
            Self::SealedAndWaiting | Self::Drawn | Self::PrizesDelivered | Self::AccountRendered
        )
    }
}

/// Valid state transitions for a raffle.
pub fn valid_transition(from: RaffleState, to: RaffleState) -> bool {
    use RaffleState::*;
    matches!(
        (from, to),
        (Draft, UnderReview)
            | (UnderReview, Scheduled)
            | (UnderReview, Draft) // returned for corrections
            | (Scheduled, Active)
            | (Active, ClosingSoon)
            | (ClosingSoon, SealedAndWaiting)
            | (SealedAndWaiting, Drawn)
            | (Drawn, PrizesDelivered)
            | (PrizesDelivered, AccountRendered)
            | (Drawn, Challenged)
            // Suspension can happen from most active states
            | (Active, Suspended)
            | (ClosingSoon, Suspended)
            | (Suspended, Active)
            | (Suspended, Cancelled)
            // Cancellation before the draw
            | (Draft, Cancelled)
            | (UnderReview, Cancelled)
            | (Scheduled, Cancelled)
            | (Active, Cancelled)
            | (ClosingSoon, Cancelled)
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CauseCategory {
    Health,
    Education,
    Housing,
    Emergency,
    Sports,
    Other,
}

/// Core raffle data. Persistence fields (id, timestamps) live in the
/// repository layer, not here.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Raffle {
    pub title: String,
    pub description: String,
    pub modality: Modality,
    pub state: RaffleState,
    pub cause: CauseCategory,
    pub beneficiary_alias: String,
    pub total_tickets: u32,
    pub ticket_price_clp: Option<u32>,
    pub max_tickets_per_person: u32,
    pub goal_clp: Option<u64>,
    pub duration_days: u32,
    pub drand_round: Option<u64>,
    pub drand_backup_round: Option<u64>,
    pub sealed_list_hash: Option<[u8; 32]>,
    pub region: Option<String>,
    pub comuna: Option<String>,
}

impl Raffle {
    pub fn is_free_entry(&self) -> bool {
        matches!(self.modality, Modality::C)
    }

    pub fn should_be_indexed(&self) -> bool {
        self.modality.is_indexed() && self.state.is_visible_in_portal()
    }
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum RaffleError {
    #[error("invalid state transition from {from:?} to {to:?}")]
    InvalidTransition { from: RaffleState, to: RaffleState },

    #[error("sealed list cannot be modified")]
    SealedListImmutable,

    #[error("draw result cannot be modified")]
    DrawResultImmutable,

    #[error("ticket limit exceeded: max {max} per person")]
    TicketLimitExceeded { max: u32 },

    #[error("raffle is not accepting tickets in state {0:?}")]
    NotAcceptingTickets(RaffleState),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_is_not_visible() {
        assert!(!RaffleState::Draft.is_visible_in_portal());
        assert!(!RaffleState::UnderReview.is_visible_in_portal());
    }

    #[test]
    fn active_states_are_visible() {
        for state in [
            RaffleState::Scheduled,
            RaffleState::Active,
            RaffleState::ClosingSoon,
            RaffleState::Drawn,
        ] {
            assert!(state.is_visible_in_portal());
        }
    }

    #[test]
    fn only_active_and_closing_allow_sales() {
        assert!(RaffleState::Active.allows_ticket_sales());
        assert!(RaffleState::ClosingSoon.allows_ticket_sales());
        assert!(!RaffleState::Scheduled.allows_ticket_sales());
        assert!(!RaffleState::Drawn.allows_ticket_sales());
    }

    #[test]
    fn sealed_states_are_immutable() {
        assert!(RaffleState::SealedAndWaiting.is_immutable());
        assert!(RaffleState::Drawn.is_immutable());
        assert!(!RaffleState::Active.is_immutable());
    }

    #[test]
    fn valid_transitions() {
        assert!(valid_transition(
            RaffleState::Draft,
            RaffleState::UnderReview
        ));
        assert!(valid_transition(
            RaffleState::Active,
            RaffleState::ClosingSoon
        ));
        assert!(valid_transition(
            RaffleState::ClosingSoon,
            RaffleState::SealedAndWaiting
        ));
    }

    #[test]
    fn invalid_transitions() {
        assert!(!valid_transition(RaffleState::Draft, RaffleState::Active));
        assert!(!valid_transition(RaffleState::Drawn, RaffleState::Active));
        assert!(!valid_transition(
            RaffleState::AccountRendered,
            RaffleState::Draft
        ));
    }

    #[test]
    fn modality_d_raffle_not_indexed() {
        let raffle = Raffle {
            title: "Test".into(),
            description: "Test".into(),
            modality: Modality::D,
            state: RaffleState::Active,
            cause: CauseCategory::Other,
            beneficiary_alias: "test".into(),
            total_tickets: 100,
            ticket_price_clp: Some(1000),
            max_tickets_per_person: 5,
            goal_clp: None,
            duration_days: 30,
            drand_round: None,
            drand_backup_round: None,
            sealed_list_hash: None,
            region: None,
            comuna: None,
        };
        assert!(!raffle.should_be_indexed());
    }

    #[test]
    fn cannot_skip_to_drawn() {
        assert!(!valid_transition(RaffleState::Active, RaffleState::Drawn));
    }
}
