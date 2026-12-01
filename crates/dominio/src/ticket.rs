//! Ticket (boleto) entity and reservation logic.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TicketStatus {
    Available,
    Reserved,
    Paid,
    FreeEntry,
    Expired,
    Cancelled,
}

impl TicketStatus {
    pub fn enters_draw(&self) -> bool {
        matches!(self, Self::Paid | Self::FreeEntry)
    }
}

/// Reservation timeout in minutes (configurable by superadmin).
pub const DEFAULT_RESERVATION_TIMEOUT_MINUTES: u32 = 15;

#[derive(Debug, Clone, thiserror::Error)]
pub enum TicketError {
    #[error("ticket {number} is not available (status: {status:?})")]
    NotAvailable { number: u32, status: TicketStatus },

    #[error("reservation expired for ticket {0}")]
    ReservationExpired(u32),

    #[error("person has reached the limit of {max} tickets for this raffle")]
    PersonLimitReached { max: u32 },

    #[error("ticket number {0} is out of range")]
    OutOfRange(u32),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_paid_and_free_enter_draw() {
        assert!(TicketStatus::Paid.enters_draw());
        assert!(TicketStatus::FreeEntry.enters_draw());
        assert!(!TicketStatus::Available.enters_draw());
        assert!(!TicketStatus::Reserved.enters_draw());
        assert!(!TicketStatus::Expired.enters_draw());
        assert!(!TicketStatus::Cancelled.enters_draw());
    }
}
