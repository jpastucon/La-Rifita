//! User entity and verification state.

use serde::{Deserialize, Serialize};

use crate::permission::Role;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub alias: String,
    pub role: Role,
    pub email_verified: bool,
    pub phone_verified: bool,
    pub totp_enabled: bool,
    pub region: Option<String>,
    pub comuna: Option<String>,
}

impl User {
    /// A person is considered verified when both email and phone are confirmed.
    /// This is required for counting the per-person ticket limit.
    pub fn is_verified_person(&self) -> bool {
        self.email_verified && self.phone_verified
    }

    pub fn requires_totp(&self) -> bool {
        matches!(
            self.role,
            Role::SuperAdmin | Role::Moderator | Role::Organization
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unverified_phone_means_not_verified() {
        let user = User {
            alias: "test".into(),
            role: Role::User,
            email_verified: true,
            phone_verified: false,
            totp_enabled: false,
            region: None,
            comuna: None,
        };
        assert!(!user.is_verified_person());
    }

    #[test]
    fn superadmin_requires_totp() {
        let user = User {
            alias: "admin".into(),
            role: Role::SuperAdmin,
            email_verified: true,
            phone_verified: true,
            totp_enabled: false,
            region: None,
            comuna: None,
        };
        assert!(user.requires_totp());
    }

    #[test]
    fn regular_user_does_not_require_totp() {
        let user = User {
            alias: "person".into(),
            role: Role::User,
            email_verified: true,
            phone_verified: true,
            totp_enabled: false,
            region: None,
            comuna: None,
        };
        assert!(!user.requires_totp());
    }
}
