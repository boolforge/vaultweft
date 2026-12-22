//! Vaultweft's platform-independent core.
//!
//! This crate intentionally starts with no third-party dependencies and no
//! cryptographic implementation. Security capabilities are added only after
//! selecting and validating suitable maintained libraries.

/// Current core package version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Minimal lifecycle model for a vault session.
///
/// This is a state marker only: it does not open, decrypt, or store a vault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VaultState {
    /// No decrypted vault session is available.
    #[default]
    Locked,
    /// A vault session has been established by a future vault engine.
    Unlocked,
}

impl VaultState {
    /// Returns whether a vault session is currently unlocked.
    pub const fn is_unlocked(self) -> bool {
        matches!(self, Self::Unlocked)
    }
}

#[cfg(test)]
mod tests {
    use super::VaultState;

    #[test]
    fn new_state_is_locked() {
        assert_eq!(VaultState::default(), VaultState::Locked);
        assert!(!VaultState::default().is_unlocked());
    }

    #[test]
    fn unlocked_state_is_reported() {
        assert!(VaultState::Unlocked.is_unlocked());
    }
}
