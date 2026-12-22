//! Vaultweft's platform-independent core.
//!
//! KDBX parsing is delegated to the pinned upstream `keepass` engine. This
//! crate does not implement cryptographic primitives itself.

/// Upstream KeePass database representation.
pub use keepass::Database;
/// Upstream key container. Callers own credential collection and lifetime.
pub use keepass::DatabaseKey;
/// Error returned when a KDBX database cannot be opened or parsed.
pub use keepass::db::DatabaseOpenError;

/// Parse a KeePass database from bytes using an already-constructed key.
///
/// This is deliberately read-only. The upstream engine's KDBX 4.1 writer is
/// experimental and may discard fields it does not model; Vaultweft does not
/// expose that writer until interoperability and preservation tests pass.
pub fn parse_database(bytes: &[u8], key: DatabaseKey) -> Result<Database, DatabaseOpenError> {
    Database::parse(bytes, key)
}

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
    use super::{DatabaseKey, VaultState, parse_database};

    #[test]
    fn rejects_empty_database_without_panicking() {
        assert!(parse_database(&[], DatabaseKey::new()).is_err());
    }

    #[test]
    fn rejects_short_header_without_panicking() {
        assert!(parse_database(&[0_u8; 12], DatabaseKey::new()).is_err());
    }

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
