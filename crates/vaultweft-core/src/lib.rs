//! Vaultweft's platform-independent core.
//!
//! KDBX parsing is delegated to the pinned upstream `keepass` engine, with a
//! bounded KDBX 4.x header preflight before the upstream parser performs KDF work.
//! This crate does not implement cryptographic primitives itself.

mod kdbx_policy;
pub mod uniffi_api;

uniffi::setup_scaffolding!();

pub use kdbx_policy::{KdbxPolicyError, KdbxResourcePolicy};
/// Upstream key container. Callers own credential collection and lifetime.
pub use keepass::DatabaseKey;

/// Errors returned while applying Vaultweft's KDBX resource policy or opening
/// a database with the upstream parser.
#[derive(Debug)]
pub enum VaultOpenError {
    /// The file exceeded the local KDBX resource policy.
    Policy(KdbxPolicyError),
    /// The upstream parser rejected the database.
    Upstream(keepass::db::DatabaseOpenError),
    /// Reading the database stream failed.
    Io(std::io::Error),
}

impl std::fmt::Display for VaultOpenError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Policy(error) => write!(formatter, "KDBX resource policy: {error}"),
            Self::Upstream(error) => write!(formatter, "KDBX parser: {error}"),
            Self::Io(error) => write!(formatter, "KDBX input read failed: {error}"),
        }
    }
}

impl std::error::Error for VaultOpenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Policy(error) => Some(error),
            Self::Upstream(error) => Some(error),
            Self::Io(error) => Some(error),
        }
    }
}

/// Parse a KeePass database after validating KDBX input and KDF resource limits.
///
/// The default policy caps input size at 512 MiB, Argon2 memory at 512 MiB,
/// Argon2 iterations at 10, parallelism at 8, and AES-KDF rounds at 50 million.
pub fn parse_database(bytes: &[u8], key: DatabaseKey) -> Result<keepass::Database, VaultOpenError> {
    parse_database_with_policy(bytes, key, &KdbxResourcePolicy::default())
}

/// Read and parse a KeePass database from a stream without reading beyond
/// the configured input limit.
///
/// The complete bounded file is still buffered because the upstream parser
/// currently accepts a byte slice, but oversized streams are rejected before
/// the excess bytes are allocated.
pub fn parse_database_from_reader<R: std::io::Read>(
    reader: R,
    key: DatabaseKey,
    policy: &KdbxResourcePolicy,
) -> Result<keepass::Database, VaultOpenError> {
    use std::io::Read as _;

    let read_limit = policy.max_input_bytes.saturating_add(1);
    let read_limit = u64::try_from(read_limit).unwrap_or(u64::MAX);
    let mut limited_reader = reader.take(read_limit);
    let mut bytes = Vec::new();
    limited_reader
        .read_to_end(&mut bytes)
        .map_err(VaultOpenError::Io)?;
    if bytes.len() > policy.max_input_bytes {
        return Err(VaultOpenError::Policy(KdbxPolicyError::InputTooLarge {
            actual: bytes.len(),
            maximum: policy.max_input_bytes,
        }));
    }
    parse_database_with_policy(&bytes, key, policy)
}

/// Parse a KeePass database with an explicit resource policy.
///
/// KDBX 4.x KDF parameters are checked before the upstream parser performs
/// key derivation. The upstream parser still owns cryptographic verification,
/// decryption and XML parsing.
pub fn parse_database_with_policy(
    bytes: &[u8],
    key: DatabaseKey,
    policy: &KdbxResourcePolicy,
) -> Result<keepass::Database, VaultOpenError> {
    kdbx_policy::validate_input(bytes, policy).map_err(VaultOpenError::Policy)?;
    keepass::Database::parse(bytes, key).map_err(VaultOpenError::Upstream)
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
    use super::{
        DatabaseKey, KdbxPolicyError, KdbxResourcePolicy, VaultOpenError, VaultState,
        parse_database, parse_database_from_reader,
    };

    #[test]
    fn rejects_empty_database_without_panicking() {
        assert!(parse_database(&[], DatabaseKey::new()).is_err());
    }

    #[test]
    fn rejects_short_header_without_panicking() {
        assert!(parse_database(&[0_u8; 12], DatabaseKey::new()).is_err());
    }

    #[test]
    fn reader_rejects_oversized_input_before_parser_invocation() {
        let policy = KdbxResourcePolicy {
            max_input_bytes: 12,
            ..KdbxResourcePolicy::default()
        };
        let input = std::io::Cursor::new(vec![0_u8; 13]);
        let result = parse_database_from_reader(input, DatabaseKey::new(), &policy);
        assert!(matches!(
            result,
            Err(VaultOpenError::Policy(
                KdbxPolicyError::InputTooLarge { .. }
            ))
        ));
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
