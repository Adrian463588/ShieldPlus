use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use sha2::{Digest, Sha256};
use shieldplus_contracts::scan::{
    QuarantineItem, QuarantineState, RestoreConflictPolicy, ScanEngine,
};
use shieldplus_storage::{Storage, StorageError};
use shieldplus_windows::fs::is_reparse_point;
use thiserror::Error;
use uuid::Uuid;

const VAULT_MAGIC: &[u8; 8] = b"SPVAULT1";
const VAULT_MASK: u8 = 0xA5;
const MAX_RESTORE_SUFFIX_ATTEMPTS: u32 = 1000;

#[derive(Debug, Error)]
pub enum QuarantineError {
    #[error("refusing unsafe reparse or missing regular file: {0}")]
    UnsafeTarget(String),
    #[error("quarantine item not found: {0}")]
    NotFound(String),
    #[error("quarantine item {id} is not in isolated state")]
    InvalidState { id: String },
    #[error("restore destination already exists: {0}")]
    RestoreConflict(String),
    #[error("vault integrity verification failed: {0}")]
    VaultCorrupted(String),
    #[error("storage failure: {0}")]
    Storage(#[from] StorageError),
    #[error("filesystem failure: {0}")]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone)]
pub struct QuarantineManager {
    vault_dir: PathBuf,
}

impl QuarantineManager {
    /// Creates a quarantine manager backed by `vault_dir`.
    ///
    /// # Errors
    /// Returns an error if `vault_dir` cannot be created or is a reparse point.
    pub fn new(vault_dir: impl Into<PathBuf>) -> Result<Self, QuarantineError> {
        let vault_dir = vault_dir.into();
        if is_reparse_point(&vault_dir) {
            return Err(QuarantineError::UnsafeTarget(
                vault_dir.display().to_string(),
            ));
        }
        fs::create_dir_all(&vault_dir)?;
        Ok(Self { vault_dir })
    }

    #[must_use]
    pub fn vault_dir(&self) -> &Path {
        &self.vault_dir
    }

    #[must_use]
    pub fn vault_file_path(&self, vault_id: &str) -> PathBuf {
        self.vault_dir.join(format!("{vault_id}.spq"))
    }

    /// Moves a detected regular non-reparse file into the non-executable quarantine vault
    /// using an atomic SQLite journal.
    ///
    /// # Errors
    /// Fails cleanly without partial loss if the target is a reparse point, missing, locked,
    /// or SQLite/vault persistence fails.
    pub fn quarantine_file(
        &self,
        store: &Storage,
        source_path: &Path,
        engine: ScanEngine,
        signature: &str,
    ) -> Result<QuarantineItem, QuarantineError> {
        if !source_path.is_absolute()
            || !source_path.is_file()
            || is_reparse_point(source_path)
            || source_path.starts_with(&self.vault_dir)
        {
            return Err(QuarantineError::UnsafeTarget(
                source_path.display().to_string(),
            ));
        }

        let id = Uuid::new_v4().to_string();
        let vault_id = Uuid::new_v4().to_string();
        let temp_vault = self.vault_dir.join(format!("{vault_id}.spq.tmp"));
        let final_vault = self.vault_file_path(&vault_id);

        let (sha256, size_bytes) = write_masked_vault_file(source_path, &temp_vault)?;
        let item = QuarantineItem {
            id: id.clone(),
            vault_id,
            original_path: source_path.to_string_lossy().into_owned(),
            sha256,
            size_bytes,
            engine,
            signature: signature.to_owned(),
            state: QuarantineState::Pending,
            created_at_unix_seconds: now_unix_seconds(),
            restored_at_unix_seconds: None,
        };

        let journal_id = store.begin_quarantine_pending(&item)?;
        if let Err(err) = fs::rename(&temp_vault, &final_vault) {
            let _ = fs::remove_file(&temp_vault);
            let _ = store.fail_quarantine_journal(&id, &journal_id);
            return Err(QuarantineError::Io(err));
        }

        if let Err(err) = fs::remove_file(source_path) {
            let _ = fs::remove_file(&final_vault);
            let _ = store.fail_quarantine_journal(&id, &journal_id);
            return Err(QuarantineError::Io(err));
        }

        store.commit_quarantine_isolated(&id, &journal_id)?;
        let mut isolated = item;
        isolated.state = QuarantineState::Isolated;
        Ok(isolated)
    }

    /// Restores an isolated quarantine item after verifying vault SHA-256 integrity.
    ///
    /// # Errors
    /// Fails if item missing, not isolated, vault corrupted, parent unsafe, or target collides
    /// under `RestoreConflictPolicy::FailIfExists`.
    pub fn restore_item(
        &self,
        store: &Storage,
        item_id: &str,
        policy: RestoreConflictPolicy,
    ) -> Result<QuarantineItem, QuarantineError> {
        let mut items = store.list_quarantine()?;
        let Some(mut item) = items.drain(..).find(|entry| entry.id == item_id) else {
            return Err(QuarantineError::NotFound(item_id.to_owned()));
        };
        if item.state != QuarantineState::Isolated {
            return Err(QuarantineError::InvalidState {
                id: item_id.to_owned(),
            });
        }

        let vault_path = self.vault_file_path(&item.vault_id);
        if !vault_path.is_file() || is_reparse_point(&vault_path) {
            return Err(QuarantineError::VaultCorrupted(
                "vault payload missing or reparse point".to_owned(),
            ));
        }

        let orig = PathBuf::from(&item.original_path);
        let parent = orig
            .parent()
            .ok_or_else(|| QuarantineError::UnsafeTarget(item.original_path.clone()))?;
        if is_reparse_point(parent) {
            return Err(QuarantineError::UnsafeTarget(parent.display().to_string()));
        }
        fs::create_dir_all(parent)?;

        let dest_path = resolve_restore_destination(&orig, policy)?;
        let staging = parent.join(format!(".shieldplus-restore-{}.tmp", Uuid::new_v4()));

        if let Err(err) = restore_masked_vault_file(&vault_path, &staging, &item.sha256) {
            let _ = fs::remove_file(&staging);
            return Err(err);
        }
        if let Err(err) = fs::rename(&staging, &dest_path) {
            let _ = fs::remove_file(&staging);
            return Err(QuarantineError::Io(err));
        }

        let restored_at = now_unix_seconds();
        store.update_quarantine_state(&item.id, QuarantineState::Restored)?;
        let _ = fs::remove_file(&vault_path);

        item.original_path = dest_path.to_string_lossy().into_owned();
        item.state = QuarantineState::Restored;
        item.restored_at_unix_seconds = Some(restored_at);
        Ok(item)
    }

    /// Permanently removes a quarantined vault artifact and marks the record deleted.
    ///
    /// # Errors
    /// Returns an error if the item does not exist or vault cleanup fails.
    pub fn delete_item(&self, store: &Storage, item_id: &str) -> Result<(), QuarantineError> {
        let items = store.list_quarantine()?;
        let Some(item) = items.into_iter().find(|entry| entry.id == item_id) else {
            return Err(QuarantineError::NotFound(item_id.to_owned()));
        };
        let vault_path = self.vault_file_path(&item.vault_id);
        if vault_path.exists() {
            fs::remove_file(&vault_path)?;
        }
        store.update_quarantine_state(item_id, QuarantineState::Deleted)?;
        Ok(())
    }

    /// Reconciles incomplete crash-interrupted `pending` quarantine journals on startup.
    ///
    /// # Errors
    /// Returns storage or filesystem errors if reconciliation fails.
    pub fn recover_pending_journals(&self, store: &Storage) -> Result<usize, QuarantineError> {
        let pending = store.pending_quarantine_journals()?;
        let mut recovered = 0_usize;
        for (journal_id, item) in pending {
            let vault_path = self.vault_file_path(&item.vault_id);
            let temp_path = self.vault_dir.join(format!("{}.spq.tmp", item.vault_id));
            let _ = fs::remove_file(&temp_path);

            let orig = Path::new(&item.original_path);
            if vault_path.is_file() && !orig.exists() {
                store.commit_quarantine_isolated(&item.id, &journal_id)?;
            } else {
                if vault_path.exists() {
                    let _ = fs::remove_file(&vault_path);
                }
                store.fail_quarantine_journal(&item.id, &journal_id)?;
            }
            recovered += 1;
        }
        Ok(recovered)
    }
}

fn write_masked_vault_file(
    source: &Path,
    dest_tmp: &Path,
) -> Result<(String, u64), QuarantineError> {
    let mut reader = File::open(source)?;
    let mut hasher = Sha256::new();
    let mut plain_size = 0_u64;

    // Pre-pass computes exact SHA-256 before writing masked header.
    let mut buf = vec![0_u8; 64 * 1024];
    loop {
        let read = reader.read(&mut buf)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
        plain_size = plain_size.saturating_add(read as u64);
    }
    let digest = hex::encode(hasher.finalize());

    let mut reader2 = File::open(source)?;
    let mut writer = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dest_tmp)?;
    writer.write_all(VAULT_MAGIC)?;
    writer.write_all(digest.as_bytes())?;
    loop {
        let read = reader2.read(&mut buf)?;
        if read == 0 {
            break;
        }
        for b in &mut buf[..read] {
            *b ^= VAULT_MASK;
        }
        writer.write_all(&buf[..read])?;
    }
    writer.sync_all()?;
    Ok((digest, plain_size))
}

fn restore_masked_vault_file(
    vault_path: &Path,
    staging_path: &Path,
    expected_sha256: &str,
) -> Result<(), QuarantineError> {
    let mut reader = File::open(vault_path)?;
    let mut header = [0_u8; 8 + 64];
    reader
        .read_exact(&mut header)
        .map_err(|_| QuarantineError::VaultCorrupted("vault header truncated".to_owned()))?;
    if &header[..8] != VAULT_MAGIC {
        return Err(QuarantineError::VaultCorrupted(
            "invalid vault magic bytes".to_owned(),
        ));
    }
    let header_hash = std::str::from_utf8(&header[8..72])
        .map_err(|_| QuarantineError::VaultCorrupted("non-UTF8 vault hash header".to_owned()))?;
    if !header_hash.eq_ignore_ascii_case(expected_sha256) {
        return Err(QuarantineError::VaultCorrupted(
            "vault header hash disagrees with catalog".to_owned(),
        ));
    }

    let mut writer = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(staging_path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0_u8; 64 * 1024];
    loop {
        let read = reader.read(&mut buf)?;
        if read == 0 {
            break;
        }
        for b in &mut buf[..read] {
            *b ^= VAULT_MASK;
        }
        hasher.update(&buf[..read]);
        writer.write_all(&buf[..read])?;
    }
    writer.sync_all()?;

    let actual_digest = hex::encode(hasher.finalize());
    if !actual_digest.eq_ignore_ascii_case(expected_sha256) {
        return Err(QuarantineError::VaultCorrupted(
            "decoded payload failed SHA-256 verification".to_owned(),
        ));
    }
    Ok(())
}

fn resolve_restore_destination(
    orig: &Path,
    policy: RestoreConflictPolicy,
) -> Result<PathBuf, QuarantineError> {
    if !orig.exists() {
        return Ok(orig.to_path_buf());
    }
    match policy {
        RestoreConflictPolicy::FailIfExists => {
            Err(QuarantineError::RestoreConflict(orig.display().to_string()))
        }
        RestoreConflictPolicy::RenameWithSuffix => {
            let parent = orig
                .parent()
                .ok_or_else(|| QuarantineError::UnsafeTarget(orig.display().to_string()))?;
            let stem = orig
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("restored");
            let ext = orig.extension().and_then(|s| s.to_str());
            for idx in 1..MAX_RESTORE_SUFFIX_ATTEMPTS {
                let candidate_name = match ext {
                    Some(extension) => format!("{stem}.restored-{idx}.{extension}"),
                    None => format!("{stem}.restored-{idx}"),
                };
                let candidate = parent.join(candidate_name);
                if !candidate.exists() {
                    return Ok(candidate);
                }
            }
            Err(QuarantineError::RestoreConflict(orig.display().to_string()))
        }
    }
}

fn now_unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
