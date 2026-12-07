use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use p256::ecdsa::{Signature, VerifyingKey, signature::Verifier};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use shieldplus_contracts::scan::UpdateChannel;
use shieldplus_windows::fs::is_reparse_point;
use thiserror::Error;
use zip::ZipArchive;

/// Uncompressed SEC1 ECDSA NIST P-256 verifying key for bundled `ShieldPlus` manifests.
pub const BUNDLED_RELEASE_VERIFYING_KEY_HEX: &str = "0409edd881602ba436f61814f93f187ec560d2feb4c52e0c2f19ee9819d73b5e6977869989699dbba581195e63c99891be5851ffe0964a60a14ac845bdef80602b";

const MAX_ZIP_ENTRIES: usize = 256;
const MAX_SINGLE_FILE_BYTES: u64 = 32 * 1024 * 1024;
const MAX_TOTAL_BUNDLE_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleFileDigest {
    pub path: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleManifest {
    pub channel: UpdateChannel,
    pub generation: u64,
    pub version: String,
    pub built_at_unix_seconds: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at_unix_seconds: Option<i64>,
    pub files: Vec<BundleFileDigest>,
    pub signature_hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreatFeedDomain {
    pub domain: String,
    pub category: String,
    pub confidence: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreatDomainFeed {
    pub schema_version: u32,
    pub domains: Vec<ThreatFeedDomain>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VulnAdvisory {
    pub cve_id: String,
    pub package_pattern: String,
    pub vendor: String,
    pub fixed_version: String,
    pub severity: String,
    pub confidence: String,
    pub source: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VulnAdvisoryFeed {
    pub schema_version: u32,
    pub advisories: Vec<VulnAdvisory>,
}

#[derive(Debug, Error)]
pub enum BundleError {
    #[error("invalid verifying key: {0}")]
    InvalidKey(String),
    #[error("bundle signature failed verification: {0}")]
    InvalidSignature(String),
    #[error("bundle generation {found} violates minimum allowed generation {minimum}")]
    DowngradeRejected { found: u64, minimum: u64 },
    #[error("bundle expired at unix timestamp {expired_at} (current {now})")]
    Expired { expired_at: i64, now: i64 },
    #[error("bundle channel mismatch: expected {expected:?}, found {found:?}")]
    ChannelMismatch {
        expected: UpdateChannel,
        found: UpdateChannel,
    },
    #[error("unsafe bundle path rejected: {0}")]
    UnsafePath(String),
    #[error("bundle file integrity mismatch for {path}: {reason}")]
    IntegrityMismatch { path: String, reason: String },
    #[error("bundle exceeds safety limits: {0}")]
    LimitExceeded(String),
    #[error("malformed bundle metadata: {0}")]
    Malformed(String),
    #[error("bundle I/O error: {0}")]
    Io(#[from] io::Error),
}

/// Computes SHA-256 digest of a byte slice formatted as lowercase hex.
#[must_use]
pub fn sha256_bytes_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Streams a regular non-reparse file and returns its `(sha256_hex, size_bytes)`.
///
/// # Errors
/// Returns an error if the path is a reparse point or cannot be opened/read.
pub fn sha256_file_hex(path: &Path) -> io::Result<(String, u64)> {
    if is_reparse_point(path) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Refusing reparse point during hashing: {}", path.display()),
        ));
    }
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 16 * 1024];
    let mut total = 0_u64;
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        total = total.saturating_add(read as u64);
    }
    Ok((hex::encode(hasher.finalize()), total))
}

#[must_use]
pub fn canonical_channel_tag(channel: UpdateChannel) -> &'static str {
    match channel {
        UpdateChannel::ClamAv => "clamAv",
        UpdateChannel::ClamAvEngine => "clamAvEngine",
        UpdateChannel::YaraRules => "yaraRules",
        UpdateChannel::ThreatFeed => "threatFeed",
        UpdateChannel::VulnerabilityFeed => "vulnerabilityFeed",
        UpdateChannel::Application => "application",
    }
}

/// Builds the canonical signing message signed by ECDSA P-256 for a `BundleManifest`.
#[must_use]
pub fn canonical_bundle_payload(manifest: &BundleManifest) -> String {
    let mut sorted = manifest.files.clone();
    sorted.sort_by(|a, b| a.path.cmp(&b.path));
    let mut lines = vec![
        "SHIELDPLUS-BUNDLE-V1".to_owned(),
        canonical_channel_tag(manifest.channel).to_owned(),
        manifest.generation.to_string(),
        manifest.version.clone(),
        manifest.built_at_unix_seconds.to_string(),
    ];
    for file in sorted {
        lines.push(format!("{}:{}:{}", file.path, file.sha256, file.size_bytes));
    }
    if let Some(expires_at) = manifest.expires_at_unix_seconds {
        lines.push(format!("EXPIRES:{expires_at}"));
    }
    lines.join("\n")
}

/// Validates a single-archive/manifest relative path, rejecting traversal or platform escapes.
///
/// # Errors
/// Returns `BundleError::UnsafePath` when the path escapes root boundaries.
pub fn validate_safe_relative_path(raw: &str) -> Result<PathBuf, BundleError> {
    if raw.is_empty()
        || raw.starts_with('/')
        || raw.starts_with('\\')
        || raw.contains('\\')
        || raw.contains(':')
        || raw.contains('\0')
    {
        return Err(BundleError::UnsafePath(raw.to_owned()));
    }
    let mut out = PathBuf::new();
    for segment in raw.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(BundleError::UnsafePath(raw.to_owned()));
        }
        out.push(segment);
    }
    Ok(out)
}

#[derive(Clone)]
pub struct BundleVerifier {
    verifying_key: VerifyingKey,
}

impl BundleVerifier {
    /// Creates a verifier pinned to `ShieldPlus`'s compiled-in ECDSA P-256 public key.
    ///
    /// # Errors
    /// Returns an error if the constant key cannot be parsed (unreachable in valid builds).
    pub fn release_default() -> Result<Self, BundleError> {
        Self::with_verifying_key_hex(BUNDLED_RELEASE_VERIFYING_KEY_HEX)
    }

    /// Creates a verifier from an explicit SEC1 hex-encoded ECDSA P-256 public key.
    ///
    /// # Errors
    /// Returns `BundleError::InvalidKey` when hex or SEC1 encoding is invalid.
    pub fn with_verifying_key_hex(sec1_hex: &str) -> Result<Self, BundleError> {
        let key_bytes =
            hex::decode(sec1_hex.trim()).map_err(|err| BundleError::InvalidKey(err.to_string()))?;
        let verifying_key = VerifyingKey::from_sec1_bytes(&key_bytes)
            .map_err(|err| BundleError::InvalidKey(err.to_string()))?;
        Ok(Self { verifying_key })
    }

    /// Verifies `manifest.json` signature, anti-rollback generation, channel, and every file digest.
    ///
    /// # Errors
    /// Returns a `BundleError` if signature, generation, path safety, or file SHA-256 fails.
    pub fn verify_directory_bundle(
        &self,
        dir: &Path,
        expected_channel: Option<UpdateChannel>,
        min_generation: u64,
    ) -> Result<BundleManifest, BundleError> {
        if is_reparse_point(dir) {
            return Err(BundleError::UnsafePath(dir.display().to_string()));
        }
        let manifest_path = dir.join("manifest.json");
        if is_reparse_point(&manifest_path) {
            return Err(BundleError::UnsafePath(manifest_path.display().to_string()));
        }
        let manifest_bytes = fs::read(&manifest_path)?;
        let manifest: BundleManifest = serde_json::from_slice(&manifest_bytes)
            .map_err(|err| BundleError::Malformed(err.to_string()))?;

        if let Some(expected) = expected_channel
            && manifest.channel != expected
        {
            return Err(BundleError::ChannelMismatch {
                expected,
                found: manifest.channel,
            });
        }
        if manifest.generation < min_generation {
            return Err(BundleError::DowngradeRejected {
                found: manifest.generation,
                minimum: min_generation,
            });
        }
        if manifest.files.is_empty() {
            return Err(BundleError::Malformed(
                "manifest must declare at least one file".to_owned(),
            ));
        }

        self.verify_manifest_signature(&manifest)?;
        if let Some(expired_at) = manifest.expires_at_unix_seconds {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
            if now > expired_at {
                return Err(BundleError::Expired { expired_at, now });
            }
        }
        verify_manifest_files(dir, &manifest.files)?;
        Ok(manifest)
    }

    /// Safely extracts a `.zip` bundle into `dest_dir`, verifying zip limits, paths, signature, and hashes.
    ///
    /// # Errors
    /// Rejects zip-slip traversal, decompression bombs, invalid signatures, and tampered payloads.
    pub fn extract_verified_zip(
        &self,
        zip_path: &Path,
        dest_dir: &Path,
        expected_channel: Option<UpdateChannel>,
        min_generation: u64,
    ) -> Result<BundleManifest, BundleError> {
        if is_reparse_point(zip_path) {
            return Err(BundleError::UnsafePath(zip_path.display().to_string()));
        }
        let metadata = fs::metadata(zip_path)?;
        if metadata.len() > MAX_TOTAL_BUNDLE_BYTES {
            return Err(BundleError::LimitExceeded(
                "archive exceeds 64 MiB bundle size cap".to_owned(),
            ));
        }
        let file = File::open(zip_path)?;
        let mut archive =
            ZipArchive::new(file).map_err(|err| BundleError::Malformed(err.to_string()))?;
        if archive.len() > MAX_ZIP_ENTRIES {
            return Err(BundleError::LimitExceeded(format!(
                "archive contains {} entries (limit {MAX_ZIP_ENTRIES})",
                archive.len()
            )));
        }

        extract_archive_entries(&mut archive, dest_dir)?;
        match self.verify_directory_bundle(dest_dir, expected_channel, min_generation) {
            Ok(manifest) => Ok(manifest),
            Err(err) => {
                let _ = fs::remove_dir_all(dest_dir);
                Err(err)
            }
        }
    }

    fn verify_manifest_signature(&self, manifest: &BundleManifest) -> Result<(), BundleError> {
        let sig_bytes = hex::decode(manifest.signature_hex.trim())
            .map_err(|err| BundleError::InvalidSignature(err.to_string()))?;
        let signature = Signature::from_slice(&sig_bytes)
            .or_else(|_| Signature::from_der(&sig_bytes))
            .map_err(|err| BundleError::InvalidSignature(err.to_string()))?;
        let payload = canonical_bundle_payload(manifest);
        self.verifying_key
            .verify(payload.as_bytes(), &signature)
            .map_err(|err| BundleError::InvalidSignature(err.to_string()))
    }
}

fn verify_manifest_files(dir: &Path, files: &[BundleFileDigest]) -> Result<(), BundleError> {
    let mut total_bytes = 0_u64;
    for entry in files {
        let rel = validate_safe_relative_path(&entry.path)?;
        let target = dir.join(rel);
        if is_reparse_point(&target) {
            return Err(BundleError::UnsafePath(target.display().to_string()));
        }
        if !target.is_file() {
            return Err(BundleError::IntegrityMismatch {
                path: entry.path.clone(),
                reason: "declared file missing".to_owned(),
            });
        }
        let (actual_hash, actual_len) = sha256_file_hex(&target)?;
        if actual_len > MAX_SINGLE_FILE_BYTES {
            return Err(BundleError::LimitExceeded(entry.path.clone()));
        }
        total_bytes = total_bytes.saturating_add(actual_len);
        if total_bytes > MAX_TOTAL_BUNDLE_BYTES {
            return Err(BundleError::LimitExceeded(
                "total bundle bytes exceed cap".to_owned(),
            ));
        }
        if actual_len != entry.size_bytes {
            return Err(BundleError::IntegrityMismatch {
                path: entry.path.clone(),
                reason: format!("expected {} bytes, got {actual_len}", entry.size_bytes),
            });
        }
        if !actual_hash.eq_ignore_ascii_case(&entry.sha256) {
            return Err(BundleError::IntegrityMismatch {
                path: entry.path.clone(),
                reason: "SHA-256 digest mismatch".to_owned(),
            });
        }
    }
    Ok(())
}

fn extract_archive_entries(
    archive: &mut ZipArchive<File>,
    dest_dir: &Path,
) -> Result<(), BundleError> {
    fs::create_dir_all(dest_dir)?;
    let mut total_written = 0_u64;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|err| BundleError::Malformed(err.to_string()))?;
        let raw_name = entry
            .name()
            .map_err(|err| BundleError::UnsafePath(err.to_string()))?
            .into_owned();
        if entry.is_dir() {
            let trimmed = raw_name.trim_end_matches('/');
            if !trimmed.is_empty() {
                let rel = validate_safe_relative_path(trimmed)?;
                fs::create_dir_all(dest_dir.join(rel))?;
            }
            continue;
        }
        let rel = validate_safe_relative_path(&raw_name)?;
        if entry.size() > MAX_SINGLE_FILE_BYTES {
            return Err(BundleError::LimitExceeded(raw_name));
        }
        let out_path = dest_dir.join(rel);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out_file = File::create(&out_path)?;
        let written = copy_bounded(&mut entry, &mut out_file, MAX_SINGLE_FILE_BYTES)?;
        total_written = total_written.saturating_add(written);
        if total_written > MAX_TOTAL_BUNDLE_BYTES {
            return Err(BundleError::LimitExceeded(
                "extracted payload exceeds 64 MiB limit".to_owned(),
            ));
        }
    }
    Ok(())
}

fn copy_bounded<R: Read>(
    reader: &mut R,
    writer: &mut File,
    limit: u64,
) -> Result<u64, BundleError> {
    let mut limited = reader.take(limit + 1);
    let copied = io::copy(&mut limited, writer)?;
    if copied > limit {
        return Err(BundleError::LimitExceeded(
            "compressed entry expanded beyond limit".to_owned(),
        ));
    }
    Ok(copied)
}
