//! Minimal UniFFI surface for opening and inspecting KeePass databases.
//!
//! The upstream keepass crate owns parsing, decryption and protected-field
//! handling. This module only exposes a narrow Android-friendly interface.

use std::sync::{Arc, Mutex};

use keepass::{db::GroupRef, Database, DatabaseKey};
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
}

/// Secret bytes returned only for an explicitly requested field.
///
/// The Rust-side buffer is wiped when UniFFI finishes serializing this record.
#[derive(Debug, uniffi::Record)]
pub struct SecretBytes {
    /// UTF-8 bytes of the requested secret.
    pub bytes: Vec<u8>,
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

    let database =
        crate::parse_database(&data, key).map_err(|_| VaultFfiError::InvalidDatabase)?;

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

    let database =
        crate::parse_database(&data, key).map_err(|_| VaultFfiError::InvalidDatabase)?;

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
        let mut pending = vec![(database.root(), String::new())];
        let mut summaries = Vec::new();

        while let Some((group, parent_path)) = pending.pop() {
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
                });
            }

            for child in group.groups() {
                pending.push((child, group_path.clone()));
            }
        }

        Ok(summaries)
    }

    /// Return a password only when explicitly requested by the caller.
    pub fn password_bytes_for_entry(
        &self,
        entry_id: String,
    ) -> Result<SecretBytes, VaultFfiError> {
        let database = self
            .database
            .lock()
            .map_err(|_| VaultFfiError::SessionUnavailable)?;
        let mut pending: Vec<GroupRef<'_>> = vec![database.root()];

        while let Some(group) = pending.pop() {
            for entry in group.entries() {
                if entry.id().uuid().to_string() == entry_id {
                    return entry
                        .get_password()
                        .map(|password| SecretBytes {
                            bytes: password.as_bytes().to_vec(),
                        })
                        .ok_or(VaultFfiError::EntryNotFound);
                }
            }
            pending.extend(group.groups());
        }

        Err(VaultFfiError::EntryNotFound)
    }

    /// Return the number of entries without exposing their contents.
    pub fn entry_count(&self) -> Result<u64, VaultFfiError> {
        let database = self
            .database
            .lock()
            .map_err(|_| VaultFfiError::SessionUnavailable)?;
        let mut pending = vec![database.root()];
        let mut count = 0_u64;

        while let Some(group) = pending.pop() {
            let group_count = u64::try_from(group.entries().count()).unwrap_or(u64::MAX);
            count = count.saturating_add(group_count);
            pending.extend(group.groups());
        }

        Ok(count)
    }
}
