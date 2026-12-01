//! Roles, permissions, and access control.
//!
//! Permissions follow the pattern `resource:action:scope`
//! (e.g., `rifa:editar:propia`).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Visitor,
    User,
    Organization,
    Moderator,
    SuperAdmin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permission {
    pub resource: String,
    pub action: String,
    pub scope: PermissionScope,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionScope {
    Own,
    Organization,
    Moderation,
    All,
}

impl Role {
    pub fn can_create_raffle(&self) -> bool {
        matches!(self, Self::User | Self::Organization)
    }

    pub fn can_sponsor_raffle(&self) -> bool {
        matches!(self, Self::Organization)
    }

    pub fn can_moderate(&self) -> bool {
        matches!(self, Self::Moderator | Self::SuperAdmin)
    }

    pub fn can_manage_users(&self) -> bool {
        matches!(self, Self::SuperAdmin)
    }

    pub fn can_manage_roles(&self) -> bool {
        matches!(self, Self::SuperAdmin)
    }

    /// Nobody — not even the superadmin — can alter a sealed list or draw result.
    pub fn can_alter_sealed_data(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_role_can_alter_sealed_data() {
        for role in [
            Role::Visitor,
            Role::User,
            Role::Organization,
            Role::Moderator,
            Role::SuperAdmin,
        ] {
            assert!(
                !role.can_alter_sealed_data(),
                "{role:?} should not be able to alter sealed data"
            );
        }
    }

    #[test]
    fn only_org_can_sponsor() {
        assert!(Role::Organization.can_sponsor_raffle());
        assert!(!Role::User.can_sponsor_raffle());
        assert!(!Role::SuperAdmin.can_sponsor_raffle());
    }

    #[test]
    fn visitor_cannot_create() {
        assert!(!Role::Visitor.can_create_raffle());
    }
}
