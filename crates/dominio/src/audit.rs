//! Append-only audit log types.
//!
//! Every administrative action is recorded. Entries are immutable —
//! even the superadmin cannot modify or delete them.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub actor_alias: String,
    pub action: AuditAction,
    pub resource_type: String,
    pub resource_id: String,
    pub detail: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuditAction {
    Create,
    Update,
    Delete,
    StateChange,
    Login,
    FailedLogin,
    RoleChange,
    SealList,
    ExecuteDraw,
    Suspend,
    Unsuspend,
    ViewPersonalData,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_entry_is_serializable() {
        let entry = AuditEntry {
            actor_alias: "admin_01".into(),
            action: AuditAction::SealList,
            resource_type: "raffle".into(),
            resource_id: "LR-2026-000001".into(),
            detail: "sealed with 150 tickets".into(),
            timestamp: 1733000000,
        };
        let json = serde_json::to_string(&entry);
        assert!(json.is_ok());
    }
}
