use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use windows::{
    Win32::{
        Foundation::{HLOCAL, LocalFree},
        Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
        },
    },
    core::PCWSTR,
};

use crate::inspection::{FileObservation, observe_file};

const BASELINE: &str = "integrity-v1.dpapi";
const MAX_BYTES: u64 = 128 * 1024;
const MAX_APPROVALS: usize = 16;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedBaseline {
    pub path: String,
    pub revision: String,
    pub approved_at: u64,
    pub observation: FileObservation,
    previous: Vec<PreviousApproval>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PreviousApproval {
    approved_at: u64,
    sha256: String,
}

/// Reads the user's saved approval and audit history.
///
/// # Errors
/// Returns an error for inaccessible, oversized, or unreadable baseline data.
pub fn load(directory: &Path) -> io::Result<Option<SavedBaseline>> {
    let input = match File::open(directory.join(BASELINE)) {
        Ok(file) => file,
        Err(reason) if reason.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(reason) => return Err(reason),
    };
    let mut data = Vec::new();
    input.take(MAX_BYTES + 1).read_to_end(&mut data)?;
    if data.len() as u64 > MAX_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Baseline exceeds its size limit.",
        ));
    }
    let decoded = protect(&data, false)?;
    let baseline: SavedBaseline = serde_json::from_slice(&decoded)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Baseline is malformed."))?;
    if baseline.previous.len() > MAX_APPROVALS {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Baseline audit exceeds its size limit.",
        ));
    }
    Ok(Some(baseline))
}

/// Re-observes a reviewed file before saving the approval as current-user DPAPI data.
///
/// # Errors
/// Rejects a stale approval, changed file, or storage failure.
pub fn approve(
    directory: &Path,
    path: &Path,
    reviewed_sha256: &str,
    previous_revision: Option<&str>,
    revision: &str,
) -> io::Result<SavedBaseline> {
    let _lock = lock_store(directory)?;
    let previous = load(directory)?;
    if previous.as_ref().map(|item| item.revision.as_str()) != previous_revision {
        return Err(conflict(
            "Baseline changed. Reload it before approving a replacement.",
        ));
    }
    let observation = observe_file(path)?;
    if observation.sha256 != reviewed_sha256 {
        return Err(conflict(
            "The file changed after inspection. Inspect it again before approving.",
        ));
    }
    let history = previous.map_or_else(Vec::new, |old| {
        let mut history = old.previous;
        history.insert(
            0,
            PreviousApproval {
                approved_at: old.approved_at,
                sha256: old.observation.sha256,
            },
        );
        history.truncate(MAX_APPROVALS);
        history
    });
    let saved = SavedBaseline {
        path: path.to_string_lossy().into_owned(),
        revision: revision.to_owned(),
        approved_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_secs(),
        observation,
        previous: history,
    };
    let ciphertext = protect(&serde_json::to_vec(&saved).map_err(io::Error::other)?, true)?;
    let temporary = directory.join(format!("integrity-{revision}.tmp"));
    let mut output = File::create_new(&temporary)?;
    let result = output
        .write_all(&ciphertext)
        .and_then(|()| output.sync_all());
    drop(output);
    let result = result.and_then(|()| fs::rename(&temporary, directory.join(BASELINE)));
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result?;
    Ok(saved)
}

/// Removes a reviewed baseline. Explicit recovery uses an absent revision for unreadable data.
///
/// # Errors
/// Returns a conflict for a replaced baseline or an I/O error if removal failed.
pub fn forget(directory: &Path, revision: Option<&str>) -> io::Result<()> {
    let _lock = lock_store(directory)?;
    match load(directory) {
        Ok(Some(saved)) if revision == Some(saved.revision.as_str()) => {}
        Ok(None) if revision.is_none() => return Ok(()),
        Err(reason) if revision.is_none() && reason.kind() == io::ErrorKind::InvalidData => {}
        _ => return Err(conflict("Baseline changed. Reload before removing it.")),
    }
    fs::remove_file(directory.join(BASELINE))
}

fn conflict(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn lock_store(directory: &Path) -> io::Result<File> {
    fs::create_dir_all(directory)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.join("integrity-v1.lock"))?;
    file.try_lock()?;
    Ok(file)
}

fn protect(bytes: &[u8], encrypt: bool) -> io::Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(bytes.len()).map_err(io::Error::other)?,
        pbData: bytes.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: DPAPI reads the input synchronously and writes an owned LocalAlloc buffer.
    // The slice is copied before LocalFree and no user interface or machine scope is requested.
    #[allow(unsafe_code)]
    unsafe {
        let status = if encrypt {
            CryptProtectData(
                &raw const input,
                PCWSTR::null(),
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &raw mut output,
            )
        } else {
            CryptUnprotectData(
                &raw const input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &raw mut output,
            )
        };
        status.map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Windows could not read or protect the baseline.",
            )
        })?;
        if output.pbData.is_null() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Windows returned empty baseline data.",
            ));
        }
        let value = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_saved_baseline_after_restart_and_rejects_stale_approval() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("fixture.txt");
        std::fs::write(&file, b"approved content").unwrap();
        let original = observe_file(&file).unwrap();
        let saved = approve(dir.path(), &file, &original.sha256, None, "revision-one").unwrap();
        let restored = load(dir.path()).unwrap().unwrap();
        assert_eq!(restored.revision, saved.revision);
        assert_eq!(restored.observation.sha256, original.sha256);

        std::fs::write(&file, b"new benign content").unwrap();
        assert!(
            approve(
                dir.path(),
                &file,
                &original.sha256,
                Some(&saved.revision),
                "revision-two"
            )
            .is_err()
        );
        let current = observe_file(&file).unwrap();
        assert!(approve(dir.path(), &file, &current.sha256, None, "revision-three").is_err());
        let updated = approve(
            dir.path(),
            &file,
            &current.sha256,
            Some(&saved.revision),
            "revision-four",
        )
        .unwrap();
        assert_eq!(updated.previous.len(), 1);
        assert_eq!(updated.previous[0].sha256, original.sha256);
        assert_ne!(updated.observation.sha256, original.sha256);

        std::fs::write(dir.path().join(BASELINE), b"unreadable data").unwrap();
        assert!(load(dir.path()).is_err());
        forget(dir.path(), None).unwrap();
        assert!(load(dir.path()).unwrap().is_none());
    }
}
