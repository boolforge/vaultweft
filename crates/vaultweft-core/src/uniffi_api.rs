//! Minimal UniFFI surface for opening and inspecting KeePass databases.
//!
//! The upstream keepass crate owns parsing, decryption and protected-field
//! handling. This module only exposes a narrow Android-friendly interface.

use std::sync::{Arc, Mutex};

use keepass::{Database, DatabaseKey, db::GroupId};
use zeroize::Zeroize;

/// Errors exposed across the foreign-language boundary.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum VaultFfiError {
    /// The input could not be opened with the supplied credentials.
    #[error("Unable to open this database. Check the file and credentials.")]
    InvalidDatabase,
    /// The session could not be accessed safely.
    #[error("The vault session is unavailable.")]
    SessionUnavailable,
    /// The requested entry is not present in this vault.
    #[error("The requested entry does not exist.")]
    EntryNotFound,
    /// A requested byte offset is outside the secret buffer.
    #[error("The requested secret byte is outside the buffer.")]
    SecretByteOutOfRange,
}

/// Non-secret metadata for one database entry.
#[derive(Debug, Clone, uniffi::Record)]
pub struct EntrySummary {
    /// Stable KeePass entry UUID.
    pub id: String,
    /// Group path, with groups separated by '/'.
    pub group_path: String,
    /// Entry title, if present.
    pub title: Option<String>,
    /// Entry username, if present.
    pub username: Option<String>,
    /// Entry URL, if present.
    pub url: Option<String>,
    /// Whether a password is available for explicit reveal.
    pub has_password: bool,
}

/// Secret bytes returned only for an explicitly requested field.
///
/// The Rust-side buffer is wiped when the secret handle is dropped.
#[derive(uniffi::Object)]
pub struct SecretBytes {
    // Keep the secret in Rust-owned memory until the handle is dropped.
    bytes: Vec<u8>,
}

#[uniffi::export]
impl SecretBytes {
    /// Return the secret length without copying the secret across the FFI.
    pub fn len(&self) -> u64 {
        u64::try_from(self.bytes.len()).unwrap_or(u64::MAX)
    }

    /// Return whether the secret is empty.
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Return one secret byte at the requested offset.
    ///
    /// Bytes cross the FFI as scalar values, avoiding an unzeroized temporary
    /// Rust Vec. The Android caller must zeroize its assembled ByteArray after
    /// use. The Rust-owned source buffer is zeroized when this handle is dropped.
    pub fn byte_at(&self, index: u64) -> Result<u8, VaultFfiError> {
        let offset = usize::try_from(index).map_err(|_| VaultFfiError::SecretByteOutOfRange)?;
        self.bytes
            .get(offset)
            .copied()
            .ok_or(VaultFfiError::SecretByteOutOfRange)
    }
}

impl Drop for SecretBytes {
    fn drop(&mut self) {
        self.bytes.zeroize();
    }
}

/// An opened database session. Dropping the final handle releases the database.
#[derive(uniffi::Object)]
pub struct VaultSession {
    database: Mutex<Database>,
}

/// Open a KDB/KDBX database using a master password.
///
/// The UTF-8 password is accepted as bytes so the caller can zeroize its
/// buffer. The Rust-side copy is zeroized after constructing the upstream
/// zeroizing DatabaseKey.
#[uniffi::export]
pub fn open_vault(
    data: Vec<u8>,
    password_utf8: Vec<u8>,
) -> Result<Arc<VaultSession>, VaultFfiError> {
    let mut password = match String::from_utf8(password_utf8) {
        Ok(password) => password,
        Err(error) => {
            let mut invalid_bytes = error.into_bytes();
            invalid_bytes.zeroize();
            return Err(VaultFfiError::InvalidDatabase);
        }
    };
    let key = DatabaseKey::new().with_password(&password);
    password.zeroize();

    let database = crate::parse_database(&data, key).map_err(|_| VaultFfiError::InvalidDatabase)?;

    Ok(Arc::new(VaultSession {
        database: Mutex::new(database),
    }))
}

/// Open a KDB/KDBX database using a master password and a KeePass key file.
///
/// KeePass key-file parsing is delegated to the upstream engine. Temporary
/// password and key-file buffers are zeroized after the key is constructed.
#[uniffi::export]
pub fn open_vault_with_keyfile(
    data: Vec<u8>,
    password_utf8: Vec<u8>,
    mut keyfile: Vec<u8>,
) -> Result<Arc<VaultSession>, VaultFfiError> {
    let mut password = match String::from_utf8(password_utf8) {
        Ok(password) => password,
        Err(error) => {
            let mut invalid_bytes = error.into_bytes();
            invalid_bytes.zeroize();
            keyfile.zeroize();
            return Err(VaultFfiError::InvalidDatabase);
        }
    };
    let password_key = DatabaseKey::new().with_password(&password);
    password.zeroize();

    let key = match password_key.with_keyfile(&mut std::io::Cursor::new(&keyfile)) {
        Ok(key) => key,
        Err(_) => {
            keyfile.zeroize();
            return Err(VaultFfiError::InvalidDatabase);
        }
    };
    keyfile.zeroize();

    let database = crate::parse_database(&data, key).map_err(|_| VaultFfiError::InvalidDatabase)?;

    Ok(Arc::new(VaultSession {
        database: Mutex::new(database),
    }))
}

#[uniffi::export]
impl VaultSession {
    /// Return non-secret metadata for all entries in the database.
    pub fn list_entries(&self) -> Result<Vec<EntrySummary>, VaultFfiError> {
        let database = self
            .database
            .lock()
            .map_err(|_| VaultFfiError::SessionUnavailable)?;
        let mut pending = vec![(database.root().id(), String::new())];
        let mut summaries = Vec::new();

        while let Some((group_id, parent_path)) = pending.pop() {
            let Some(group) = database.group(group_id) else {
                continue;
            };
            let group_path = if parent_path.is_empty() {
                group.name.clone()
            } else {
                format!("{parent_path}/{}", group.name)
            };

            for entry in group.entries() {
                summaries.push(EntrySummary {
                    id: entry.id().uuid().to_string(),
                    group_path: group_path.clone(),
                    title: entry.get_title().map(str::to_owned),
                    username: entry.get_username().map(str::to_owned),
                    url: entry.get_url().map(str::to_owned),
                    has_password: entry.get_password().is_some(),
                });
            }

            for child in group.groups() {
                pending.push((child.id(), group_path.clone()));
            }
        }

        Ok(summaries)
    }

    /// Return a password only when explicitly requested by the caller.
    pub fn password_bytes_for_entry(
        &self,
        entry_id: String,
    ) -> Result<Arc<SecretBytes>, VaultFfiError> {
        let database = self
            .database
            .lock()
            .map_err(|_| VaultFfiError::SessionUnavailable)?;
        let mut pending: Vec<GroupId> = vec![database.root().id()];

        while let Some(group_id) = pending.pop() {
            let Some(group) = database.group(group_id) else {
                continue;
            };
            for entry in group.entries() {
                if entry.id().uuid().to_string() == entry_id {
                    return entry
                        .get_password()
                        .map(|password| {
                            Arc::new(SecretBytes {
                                bytes: password.as_bytes().to_vec(),
                            })
                        })
                        .ok_or(VaultFfiError::EntryNotFound);
                }
            }
            pending.extend(group.groups().map(|child| child.id()));
        }

        Err(VaultFfiError::EntryNotFound)
    }

    /// Return the number of entries without exposing their contents.
    pub fn entry_count(&self) -> Result<u64, VaultFfiError> {
        let database = self
            .database
            .lock()
            .map_err(|_| VaultFfiError::SessionUnavailable)?;
        let mut pending: Vec<GroupId> = vec![database.root().id()];
        let mut count = 0_u64;

        while let Some(group_id) = pending.pop() {
            let Some(group) = database.group(group_id) else {
                continue;
            };
            let group_count = u64::try_from(group.entries().count()).unwrap_or(u64::MAX);
            count = count.saturating_add(group_count);
            pending.extend(group.groups().map(|child| child.id()));
        }

        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::{SecretBytes, VaultFfiError};

    #[test]
    fn secret_bytes_support_bounded_scalar_access() {
        let secret = SecretBytes {
            bytes: b"vault".to_vec(),
        };

        assert_eq!(secret.len(), 5);
        assert!(!secret.is_empty());
        assert!(matches!(secret.byte_at(1), Ok(b'a')));
        assert!(matches!(
            secret.byte_at(5),
            Err(VaultFfiError::SecretByteOutOfRange)
        ));
    }

    #[test]
    fn upstream_unprotected_values_are_zeroized_on_drop() {
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        use zeroize::Zeroize;

        #[derive(Debug)]
        struct DropProbe(Arc<AtomicBool>);

        impl Zeroize for DropProbe {
            fn zeroize(&mut self) {
                self.0.store(true, Ordering::SeqCst);
            }
        }

        let wiped = Arc::new(AtomicBool::new(false));
        {
            let _value: keepass::db::Value<DropProbe> =
                keepass::db::Value::unprotected(DropProbe(wiped.clone()));
            assert!(!wiped.load(Ordering::SeqCst));
        }
        assert!(wiped.load(Ordering::SeqCst));
    }

    #[test]
    fn empty_secret_is_reported_without_reading_a_byte() {
        let secret = SecretBytes { bytes: Vec::new() };

        assert_eq!(secret.len(), 0);
        assert!(secret.is_empty());
    }
}
