use std::{
    cmp::Ordering,
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde_json::Value;
use shieldplus_contracts::scan::{
    ChannelCheckState, UpdateChannel, UpdateChannelStatus, UpdateGeneration, UpdateJobSummary,
    UpdateStatusOverview,
};
use shieldplus_storage::{Storage, StorageError};
use shieldplus_windows::http::{
    HttpFetchError, download_https_to_file, fetch_https_bytes, parse_allowed_https_url,
};
use thiserror::Error;
use uuid::Uuid;

use crate::{
    YaraScanner,
    bundles::{
        BundleError, BundleVerifier, ThreatDomainFeed, VulnAdvisoryFeed, canonical_channel_tag,
        sha256_bytes_hex, sha256_file_hex,
    },
    clamav::{
        ClamAvScanner, discover_clamscan_executable, discover_freshclam_executable,
        has_clamav_database_files, probe_clamscan_engine_version,
    },
};

pub const SHIELDPLUS_RELEASES_API: &str =
    "https://api.github.com/repos/Adrian463588/ShieldPlus/releases?per_page=8";
pub const CLAMAV_RELEASES_API: &str =
    "https://api.github.com/repos/Cisco-Talos/clamav/releases/latest";

const FRESHCLAM_TIMEOUT: Duration = Duration::from_secs(180);
const HTTP_CHECK_TIMEOUT_MS: i32 = 8_000;
const HTTP_DOWNLOAD_TIMEOUT_MS: i32 = 120_000;
const MAX_RELEASE_JSON_BYTES: usize = 512 * 1024;
const MAX_SUMS_BYTES: usize = 128 * 1024;
const MAX_INSTALLER_BYTES: usize = 256 * 1024 * 1024;
const MAX_OUTPUT_BYTES: usize = 16_384;
const STALE_DEF_SECONDS: u64 = 24 * 3600;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedGithubRelease {
    pub version: String,
    pub notes: Option<String>,
    pub asset_url: Option<String>,
    pub asset_name: Option<String>,
    pub asset_size_bytes: Option<u64>,
    pub checksums_url: Option<String>,
}

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("bundle verification failed: {0}")]
    Bundle(#[from] BundleError),
    #[error("storage error: {0}")]
    Storage(#[from] StorageError),
    #[error("update payload validation failed: {0}")]
    InvalidPayload(String),
    #[error("required update binary unavailable: {0}")]
    EngineUnavailable(String),
    #[error("freshclam update process failed: {0}")]
    FreshClamFailed(String),
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone)]
pub struct UpdateManager {
    data_dir: PathBuf,
}

impl UpdateManager {
    /// Creates an updater anchored at `data_dir`.
    ///
    /// # Errors
    /// Returns an error if definition directories cannot be created.
    pub fn new(data_dir: impl Into<PathBuf>) -> Result<Self, UpdateError> {
        let data_dir = data_dir.into();
        fs::create_dir_all(data_dir.join("definitions"))?;
        Ok(Self { data_dir })
    }

    #[must_use]
    pub fn clamav_db_dir(&self) -> PathBuf {
        self.data_dir.join("definitions").join("clamav")
    }

    #[must_use]
    pub fn channel_dir(&self, channel: UpdateChannel) -> PathBuf {
        self.data_dir
            .join("definitions")
            .join(canonical_channel_tag(channel))
    }

    /// Bootstraps bundled verified YARA rules and threat/vulnerability feeds on first startup.
    ///
    /// # Errors
    /// Fails if bundled manifests fail signature or digest verification.
    pub fn bootstrap_bundled_resources(
        &self,
        resource_root: &Path,
        storage: &Storage,
    ) -> Result<(), UpdateError> {
        let verifier = BundleVerifier::release_default()?;
        let existing = storage.list_generations()?;

        let rules_dir = resource_root.join("rules");
        if rules_dir.is_dir()
            && !existing
                .iter()
                .any(|gen_entry| gen_entry.channel == UpdateChannel::YaraRules && gen_entry.active)
        {
            self.install_directory_generation(
                storage,
                &rules_dir,
                UpdateChannel::YaraRules,
                "bundled",
                &verifier,
                1,
            )?;
        }

        let feeds_dir = resource_root.join("feeds");
        if feeds_dir.is_dir()
            && !existing
                .iter()
                .any(|gen_entry| gen_entry.channel == UpdateChannel::ThreatFeed && gen_entry.active)
        {
            self.install_directory_generation(
                storage,
                &feeds_dir,
                UpdateChannel::ThreatFeed,
                "bundled",
                &verifier,
                1,
            )?;
        }

        Ok(())
    }

    /// Verifies and imports a signed offline `.zip` bundle with anti-downgrade protection.
    ///
    /// # Errors
    /// Rejects signature errors, zip-slip paths, downgrade generations, and invalid rule/feed payloads.
    pub fn import_offline_bundle(
        &self,
        storage: &Storage,
        zip_path: &Path,
        expected_channel: Option<UpdateChannel>,
        verifier: &BundleVerifier,
    ) -> Result<UpdateGeneration, UpdateError> {
        let highest = highest_generation_for_channel(storage, expected_channel)?;
        let staging = self
            .data_dir
            .join("definitions")
            .join(format!("staging-{}", Uuid::new_v4()));
        let manifest = verifier.extract_verified_zip(zip_path, &staging, expected_channel, 1)?;

        let channel_min = if expected_channel.is_some() {
            highest.saturating_add(1)
        } else {
            highest_generation_for_channel(storage, Some(manifest.channel))?.saturating_add(1)
        };
        if manifest.generation < channel_min {
            let _ = fs::remove_dir_all(&staging);
            return Err(UpdateError::Bundle(BundleError::DowngradeRejected {
                found: manifest.generation,
                minimum: channel_min,
            }));
        }

        if let Err(err) = validate_channel_payload(manifest.channel, &staging) {
            let _ = fs::remove_dir_all(&staging);
            return Err(err);
        }

        let target_dir = self
            .channel_dir(manifest.channel)
            .join(format!("gen-{}", manifest.generation));
        if target_dir.exists() {
            let _ = fs::remove_dir_all(&target_dir);
        }
        if let Some(parent) = target_dir.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::rename(&staging, &target_dir)?;

        let manifest_hash = sha256_bytes_hex(&fs::read(target_dir.join("manifest.json"))?);
        let gen_entry = UpdateGeneration {
            id: format!(
                "{}-{}",
                canonical_channel_tag(manifest.channel),
                manifest.generation
            ),
            channel: manifest.channel,
            version: manifest.version.clone(),
            signature_version: u32::try_from(manifest.generation).ok(),
            source: "offline".to_owned(),
            manifest_hash,
            verified_at_unix_seconds: now_unix_seconds(),
            active: true,
        };
        storage.activate_generation(&gen_entry)?;
        storage.invalidate_smart_cache()?;
        storage.record_update_job(&UpdateJobSummary {
            id: Uuid::new_v4().to_string(),
            channel: manifest.channel,
            version: manifest.version,
            state: "succeeded".to_owned(),
            message: format!("Imported verified offline bundle ({})", gen_entry.id),
            reboot_required: false,
            timestamp_unix_seconds: now_unix_seconds(),
        })?;
        Ok(gen_entry)
    }

    /// Executes `freshclam.exe` into a staging directory, verifies with `clamscan --version`,
    /// and swaps atomically while preserving rollback.
    ///
    /// # Errors
    /// Leaves the existing database untouched and logs failure when `freshclam` or verification fails.
    pub fn run_freshclam_update(
        &self,
        storage: &Storage,
        clamscan_exe: Option<&Path>,
    ) -> Result<UpdateJobSummary, UpdateError> {
        let Some(freshclam_exe) = discover_freshclam_executable(clamscan_exe) else {
            let msg = "FreshClam executable is not installed on this device.".to_owned();
            let job = failed_job(UpdateChannel::ClamAv, &msg);
            let _ = storage.record_update_job(&job);
            return Err(UpdateError::EngineUnavailable(msg));
        };
        let clamscan_path = clamscan_exe
            .map(Path::to_path_buf)
            .or_else(|| {
                freshclam_exe
                    .parent()
                    .map(|p| p.join("clamscan.exe"))
                    .filter(|p| p.is_file())
            })
            .or_else(discover_clamscan_executable)
            .ok_or_else(|| {
                UpdateError::EngineUnavailable(
                    "ClamAV scanner binary missing to verify staged signatures.".to_owned(),
                )
            })?;

        let prev_db_version = {
            let active_dir = self.clamav_db_dir();
            if has_clamav_database_files(&active_dir) {
                ClamAvScanner::new(&clamscan_path, &active_dir, Duration::from_secs(30))
                    .ok()
                    .and_then(|s| s.probe().ok().map(|(v, _)| v.database_version))
            } else {
                None
            }
        };

        let active_dir = self.clamav_db_dir();
        let staging_dir = self.data_dir.join("definitions").join("clamav_staging");
        if staging_dir.exists() {
            let _ = fs::remove_dir_all(&staging_dir);
        }
        fs::create_dir_all(&staging_dir)?;
        if has_clamav_database_files(&active_dir) {
            copy_dir_files(&active_dir, &staging_dir)?;
        }

        let conf_path = staging_dir.join("freshclam.conf");
        let conf_body = format!(
            "DatabaseDirectory {}\nDatabaseMirror database.clamav.net\nForeground yes\nLogTime yes\n",
            staging_dir.display()
        );
        fs::write(&conf_path, conf_body)?;

        let run_result = run_freshclam_process(&freshclam_exe, &conf_path);
        let _ = fs::remove_file(&conf_path);
        if let Err(err) = run_result {
            let _ = fs::remove_dir_all(&staging_dir);
            let job = failed_job(UpdateChannel::ClamAv, &err.to_string());
            let _ = storage.record_update_job(&job);
            return Err(err);
        }

        let scanner = ClamAvScanner::new(&clamscan_path, &staging_dir, Duration::from_secs(60))
            .map_err(|e| UpdateError::FreshClamFailed(e.to_string()))?;
        let (version, _) = scanner
            .probe()
            .map_err(|e| UpdateError::FreshClamFailed(format!("Staged database rejected: {e}")))?;

        let prev_dir = self.data_dir.join("definitions").join("clamav_previous");
        if prev_dir.exists() {
            let _ = fs::remove_dir_all(&prev_dir);
        }
        if active_dir.exists() {
            fs::rename(&active_dir, &prev_dir)?;
        }
        if let Err(err) = fs::rename(&staging_dir, &active_dir) {
            if prev_dir.exists() && !active_dir.exists() {
                let _ = fs::rename(&prev_dir, &active_dir);
            }
            return Err(UpdateError::Io(err));
        }

        record_freshclam_activation(storage, &version, prev_db_version, prev_dir.is_dir())
    }

    /// Rolls back `channel` to the previous verified generation and clears Smart Scan cache.
    ///
    /// # Errors
    /// Returns an error if no previous generation exists.
    pub fn rollback_channel(
        &self,
        storage: &Storage,
        channel: UpdateChannel,
    ) -> Result<UpdateGeneration, UpdateError> {
        let restored = storage.rollback_generation(channel)?;
        if channel == UpdateChannel::ClamAv {
            let active_dir = self.clamav_db_dir();
            let prev_dir = self.data_dir.join("definitions").join("clamav_previous");
            if prev_dir.is_dir() && has_clamav_database_files(&prev_dir) {
                let tmp_swap = self.data_dir.join("definitions").join("clamav_swap");
                let _ = fs::remove_dir_all(&tmp_swap);
                if active_dir.exists() {
                    let _ = fs::rename(&active_dir, &tmp_swap);
                }
                fs::rename(&prev_dir, &active_dir)?;
                if tmp_swap.exists() {
                    let _ = fs::rename(&tmp_swap, &prev_dir);
                }
            }
        }
        storage.invalidate_smart_cache()?;
        storage.record_update_job(&UpdateJobSummary {
            id: Uuid::new_v4().to_string(),
            channel,
            version: restored.version.clone(),
            state: "rolledBack".to_owned(),
            message: format!("Rolled back {:?} to {}", channel, restored.id),
            reboot_required: false,
            timestamp_unix_seconds: now_unix_seconds(),
        })?;
        Ok(restored)
    }

    /// Loads and compiles the active YARA-X rule generation.
    ///
    /// # Errors
    /// Returns an error if stored rule files are unreadable or invalid.
    pub fn load_active_yara(
        &self,
        storage: &Storage,
    ) -> Result<Option<(YaraScanner, String)>, UpdateError> {
        let gens = storage.list_generations()?;
        let Some(active) = gens
            .into_iter()
            .find(|g| g.channel == UpdateChannel::YaraRules && g.active)
        else {
            return Ok(None);
        };
        let gen_num = active
            .signature_version
            .map_or_else(|| "1".to_owned(), |v| v.to_string());
        let dir = self
            .channel_dir(UpdateChannel::YaraRules)
            .join(format!("gen-{gen_num}"));
        let yar_files = collect_yar_files(&dir)?;
        if yar_files.is_empty() {
            return Ok(None);
        }
        let scanner =
            YaraScanner::compile_files(&yar_files).map_err(UpdateError::InvalidPayload)?;
        Ok(Some((scanner, active.id)))
    }

    /// Loads active verified threat/tracker/parental domain feed from disk.
    ///
    /// # Errors
    /// Returns an error if the active feed file cannot be parsed.
    pub fn load_active_threat_feed(
        &self,
        storage: &Storage,
    ) -> Result<Option<ThreatDomainFeed>, UpdateError> {
        let Some(dir) = self.active_channel_dir(storage, UpdateChannel::ThreatFeed)? else {
            return Ok(None);
        };
        let path = dir.join("threat-domains.json");
        if !path.is_file() {
            return Ok(None);
        }
        let feed: ThreatDomainFeed = serde_json::from_slice(&fs::read(path)?)
            .map_err(|e| UpdateError::InvalidPayload(e.to_string()))?;
        Ok(Some(feed))
    }

    /// Loads active verified vulnerability advisory feed from disk.
    ///
    /// # Errors
    /// Returns an error if the active advisory file cannot be parsed.
    pub fn load_active_vuln_feed(
        &self,
        storage: &Storage,
    ) -> Result<Option<VulnAdvisoryFeed>, UpdateError> {
        if let Some(dir) = self.active_channel_dir(storage, UpdateChannel::VulnerabilityFeed)? {
            let path = dir.join("vuln-advisories.json");
            if path.is_file() {
                let feed: VulnAdvisoryFeed = serde_json::from_slice(&fs::read(path)?)
                    .map_err(|e| UpdateError::InvalidPayload(e.to_string()))?;
                return Ok(Some(feed));
            }
        }
        let Some(dir) = self.active_channel_dir(storage, UpdateChannel::ThreatFeed)? else {
            return Ok(None);
        };
        let path = dir.join("vuln-advisories.json");
        if !path.is_file() {
            return Ok(None);
        }
        let feed: VulnAdvisoryFeed = serde_json::from_slice(&fs::read(path)?)
            .map_err(|e| UpdateError::InvalidPayload(e.to_string()))?;
        Ok(Some(feed))
    }

    /// Builds unified 5-channel update status overview from verified storage records and live engine probes.
    ///
    /// # Errors
    /// Returns storage query errors if any.
    pub fn overview(
        &self,
        storage: &Storage,
        clamav: Option<&ClamAvScanner>,
    ) -> Result<UpdateStatusOverview, UpdateError> {
        let all_gens = storage.list_generations()?;
        let mut active_generations: Vec<UpdateGeneration> =
            all_gens.iter().filter(|g| g.active).cloned().collect();
        let probed_clam = clamav.and_then(|s| s.probe().ok());
        if let Some((ref ver, _)) = probed_clam {
            let built_at = ver
                .database_built_at
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            if !active_generations
                .iter()
                .any(|g| g.channel == UpdateChannel::ClamAv)
            {
                active_generations.push(UpdateGeneration {
                    id: format!("clamAv-{}", ver.database_version),
                    channel: UpdateChannel::ClamAv,
                    version: format!("{}/{}", ver.engine_version, ver.database_version),
                    signature_version: Some(ver.database_version),
                    source: "installed".to_owned(),
                    manifest_hash: String::new(),
                    verified_at_unix_seconds: built_at,
                    active: true,
                });
            }
        }
        let persisted = storage.list_channel_states()?;
        let channels = build_five_channel_statuses(
            &all_gens,
            &active_generations,
            &persisted,
            probed_clam.as_ref().map(|(v, _)| v),
        );
        let overall_state = derive_overall_state(&channels);
        let last_checked_unix_seconds = channels
            .iter()
            .filter_map(|c| c.last_checked_unix_seconds)
            .max();
        let recent_jobs = storage.list_update_jobs()?;
        let fallback_clamscan = discover_clamscan_executable();
        let freshclam_available = discover_freshclam_executable(
            clamav
                .map(ClamAvScanner::executable)
                .or(fallback_clamscan.as_deref()),
        )
        .is_some();

        Ok(UpdateStatusOverview {
            channels,
            overall_state,
            last_checked_unix_seconds,
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            generations: active_generations,
            recent_jobs,
            freshclam_available,
            offline_mode_note: "Online release checks use OS TLS against GitHub Releases and FreshClam mirrors; signed offline bundles always work offline.".to_owned(),
        })
    }

    /// Queries upstream GitHub Releases and local verified engine/rule metadata without fabricating `UpToDate` on failure.
    ///
    /// # Errors
    /// Returns `UpdateError` only if SQLite persistence fails; network failures are recorded honestly per channel.
    pub fn check_for_updates(
        &self,
        storage: &Storage,
        clamav: Option<&ClamAvScanner>,
    ) -> Result<UpdateStatusOverview, UpdateError> {
        let now = now_unix_seconds();
        let app_ver = env!("CARGO_PKG_VERSION").to_owned();
        let app_state = check_github_channel(
            UpdateChannel::Application,
            "ShieldPlus application",
            Some(app_ver),
            SHIELDPLUS_RELEASES_API,
            "ShieldPlus_",
            ".exe",
            now,
        );
        storage.upsert_channel_state(&app_state)?;

        let installed_clam_engine = clamav
            .and_then(|s| s.probe().ok().map(|(v, _)| v.engine_version))
            .or_else(|| {
                discover_clamscan_executable().and_then(|p| probe_clamscan_engine_version(&p))
            });
        let clam_engine_state = if installed_clam_engine.is_some() {
            check_github_channel(
                UpdateChannel::ClamAvEngine,
                "ClamAV engine",
                installed_clam_engine,
                CLAMAV_RELEASES_API,
                "clamav-",
                ".win.x64.zip",
                now,
            )
        } else {
            UpdateChannelStatus {
                channel: UpdateChannel::ClamAvEngine,
                display_name: "ClamAV engine".to_owned(),
                installed_version: None,
                latest_version: None,
                last_checked_unix_seconds: Some(now),
                last_installed_unix_seconds: None,
                state: ChannelCheckState::Unavailable,
                source: "local".to_owned(),
                verification_status: "missing".to_owned(),
                available_size_bytes: None,
                release_notes: None,
                download_url: None,
                expected_sha256: None,
                error_message: Some(
                    "ClamAV executable was not detected on this device.".to_owned(),
                ),
                rollback_available: false,
            }
        };
        storage.upsert_channel_state(&clam_engine_state)?;

        let gens = storage.list_generations()?;
        let clam_def_status = assess_clamav_definitions(clamav, &gens, now);
        storage.upsert_channel_state(&clam_def_status)?;

        for (channel, title) in [
            (UpdateChannel::YaraRules, "YARA rules"),
            (UpdateChannel::ThreatFeed, "Threat intelligence"),
        ] {
            let status = assess_bundle_channel(channel, title, &gens, &app_state, now);
            storage.upsert_channel_state(&status)?;
        }

        self.overview(storage, clamav)
    }

    /// Runs live `check_for_updates` plus `freshclam.exe` definition update when available.
    ///
    /// # Errors
    /// Returns `UpdateError` if persistence fails.
    pub fn run_all_updates(
        &self,
        storage: &Storage,
        clamav: Option<&ClamAvScanner>,
    ) -> Result<UpdateStatusOverview, UpdateError> {
        let _ = self.check_for_updates(storage, clamav)?;
        let exe_opt = clamav
            .map(|c| c.executable().to_path_buf())
            .or_else(discover_clamscan_executable);
        if discover_freshclam_executable(exe_opt.as_deref()).is_some()
            && let Err(err) = self.run_freshclam_update(storage, exe_opt.as_deref())
        {
            let now = now_unix_seconds();
            let err_state = if err.to_string().to_ascii_lowercase().contains("offline")
                || err
                    .to_string()
                    .to_ascii_lowercase()
                    .contains("can't connect")
                || err.to_string().to_ascii_lowercase().contains("resolve")
            {
                ChannelCheckState::Offline
            } else {
                ChannelCheckState::UpdateFailed
            };
            let _ = storage.upsert_channel_state(&UpdateChannelStatus {
                channel: UpdateChannel::ClamAv,
                display_name: "Virus definitions".to_owned(),
                installed_version: None,
                latest_version: None,
                last_checked_unix_seconds: Some(now),
                last_installed_unix_seconds: None,
                state: err_state,
                source: "freshclam".to_owned(),
                verification_status: "failed".to_owned(),
                available_size_bytes: None,
                release_notes: None,
                download_url: None,
                expected_sha256: None,
                error_message: Some(err.to_string()),
                rollback_available: false,
            });
        }
        let refreshed_clam =
            ClamAvScanner::discover_installed(Some(&self.clamav_db_dir()), Duration::from_secs(60))
                .ok()
                .flatten();
        self.overview(storage, refreshed_clam.as_ref().or(clamav))
    }

    /// Downloads the verified `ShieldPlus` installer `.exe` and confirms its SHA-256 checksum from `SHA256SUMS.txt`.
    ///
    /// # Errors
    /// Fails if no update URL/SHA-256 is staged, network fails, or SHA-256 digest mismatches.
    pub fn stage_verified_app_installer(
        &self,
        storage: &Storage,
        expected_version: Option<&str>,
    ) -> Result<PathBuf, UpdateError> {
        let app_status = storage
            .list_channel_states()?
            .into_iter()
            .find(|c| c.channel == UpdateChannel::Application)
            .ok_or_else(|| {
                UpdateError::InvalidPayload(
                    "Check for updates first before installing an application release.".to_owned(),
                )
            })?;
        let download_url = app_status.download_url.clone().ok_or_else(|| {
            UpdateError::InvalidPayload(
                "No installer download URL available for this release.".to_owned(),
            )
        })?;
        let _ = parse_allowed_https_url(&download_url)
            .map_err(|e| UpdateError::InvalidPayload(e.to_string()))?;
        let expected_sha = app_status.expected_sha256.clone().ok_or_else(|| {
            UpdateError::InvalidPayload(
                "Release SHA-256 checksum metadata is missing; refusing unverified installer download."
                    .to_owned(),
            )
        })?;
        if let Some(req_ver) = expected_version
            && app_status.latest_version.as_deref() != Some(req_ver)
        {
            return Err(UpdateError::InvalidPayload(format!(
                "Requested version {req_ver} does not match staged release {:?}.",
                app_status.latest_version
            )));
        }

        let file_name = download_url
            .rsplit('/')
            .next()
            .filter(|name| {
                Path::new(name)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
                    && !name.contains("..")
            })
            .unwrap_or("ShieldPlus-update-setup.exe");
        let downloads_dir = self.data_dir.join("downloads");
        fs::create_dir_all(&downloads_dir)?;
        let dest_path = downloads_dir.join(file_name);

        download_https_to_file(
            &download_url,
            &dest_path,
            MAX_INSTALLER_BYTES,
            HTTP_DOWNLOAD_TIMEOUT_MS,
        )
        .map_err(|e| {
            let _ = fs::remove_file(&dest_path);
            UpdateError::InvalidPayload(e.to_string())
        })?;

        let (actual_sha, _) = sha256_file_hex(&dest_path)?;
        if !actual_sha.eq_ignore_ascii_case(expected_sha.trim()) {
            let _ = fs::remove_file(&dest_path);
            return Err(UpdateError::InvalidPayload(format!(
                "Downloaded installer SHA-256 mismatch (expected {expected_sha}, got {actual_sha})."
            )));
        }
        Ok(dest_path)
    }

    fn active_channel_dir(
        &self,
        storage: &Storage,
        channel: UpdateChannel,
    ) -> Result<Option<PathBuf>, UpdateError> {
        let active = storage
            .list_generations()?
            .into_iter()
            .find(|g| g.channel == channel && g.active);
        Ok(active.map(|g| {
            let gen_num = g
                .signature_version
                .map_or_else(|| "1".to_owned(), |v| v.to_string());
            self.channel_dir(channel).join(format!("gen-{gen_num}"))
        }))
    }

    fn install_directory_generation(
        &self,
        storage: &Storage,
        source_dir: &Path,
        channel: UpdateChannel,
        source_label: &str,
        verifier: &BundleVerifier,
        min_gen: u64,
    ) -> Result<UpdateGeneration, UpdateError> {
        let manifest = verifier.verify_directory_bundle(source_dir, Some(channel), min_gen)?;
        validate_channel_payload(channel, source_dir)?;
        let target_dir = self
            .channel_dir(channel)
            .join(format!("gen-{}", manifest.generation));
        if target_dir.exists() {
            fs::remove_dir_all(&target_dir)?;
        }
        fs::create_dir_all(&target_dir)?;
        copy_dir_files(source_dir, &target_dir)?;

        let manifest_hash = sha256_bytes_hex(&fs::read(target_dir.join("manifest.json"))?);
        let gen_entry = UpdateGeneration {
            id: format!("{}-{}", canonical_channel_tag(channel), manifest.generation),
            channel,
            version: manifest.version,
            signature_version: u32::try_from(manifest.generation).ok(),
            source: source_label.to_owned(),
            manifest_hash,
            verified_at_unix_seconds: now_unix_seconds(),
            active: true,
        };
        storage.activate_generation(&gen_entry)?;
        Ok(gen_entry)
    }
}

fn highest_generation_for_channel(
    storage: &Storage,
    channel: Option<UpdateChannel>,
) -> Result<u64, UpdateError> {
    let gens = storage.list_generations()?;
    let max = gens
        .into_iter()
        .filter(|g| channel.is_none_or(|c| g.channel == c))
        .filter_map(|g| g.signature_version.map(u64::from))
        .max()
        .unwrap_or(0);
    Ok(max)
}

fn validate_channel_payload(channel: UpdateChannel, dir: &Path) -> Result<(), UpdateError> {
    match channel {
        UpdateChannel::YaraRules => {
            let files = collect_yar_files(dir)?;
            if files.is_empty() {
                return Err(UpdateError::InvalidPayload(
                    "YARA rule bundle contains no .yar files".to_owned(),
                ));
            }
            YaraScanner::compile_files(&files).map_err(UpdateError::InvalidPayload)?;
        }
        UpdateChannel::ThreatFeed => {
            let feed_path = dir.join("threat-domains.json");
            let _: ThreatDomainFeed = serde_json::from_slice(&fs::read(&feed_path)?)
                .map_err(|e| UpdateError::InvalidPayload(e.to_string()))?;
            let vuln_path = dir.join("vuln-advisories.json");
            if vuln_path.is_file() {
                let _: VulnAdvisoryFeed = serde_json::from_slice(&fs::read(&vuln_path)?)
                    .map_err(|e| UpdateError::InvalidPayload(e.to_string()))?;
            }
        }
        UpdateChannel::VulnerabilityFeed => {
            let vuln_path = dir.join("vuln-advisories.json");
            let _: VulnAdvisoryFeed = serde_json::from_slice(&fs::read(&vuln_path)?)
                .map_err(|e| UpdateError::InvalidPayload(e.to_string()))?;
        }
        UpdateChannel::ClamAv | UpdateChannel::ClamAvEngine | UpdateChannel::Application => {}
    }
    Ok(())
}

fn collect_yar_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    if !dir.is_dir() {
        return Ok(files);
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("yar"))
        {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn copy_dir_files(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let file_name = entry.file_name();
        if path.is_file() {
            fs::copy(&path, dst.join(file_name))?;
        }
    }
    Ok(())
}

fn run_freshclam_process(exe: &Path, conf_path: &Path) -> Result<(), UpdateError> {
    let mut child = Command::new(exe)
        .arg("--config-file")
        .arg(conf_path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let started = Instant::now();
    loop {
        match child.try_wait()? {
            Some(status) => {
                let mut stdout_buf = String::new();
                let mut stderr_buf = String::new();
                if let Some(out) = child.stdout.take() {
                    let _ = out
                        .take(MAX_OUTPUT_BYTES as u64)
                        .read_to_string(&mut stdout_buf);
                }
                if let Some(err) = child.stderr.take() {
                    let _ = err
                        .take(MAX_OUTPUT_BYTES as u64)
                        .read_to_string(&mut stderr_buf);
                }
                if status.success() {
                    return Ok(());
                }
                let detail = if stderr_buf.trim().is_empty() {
                    stdout_buf.trim().to_owned()
                } else {
                    stderr_buf.trim().to_owned()
                };
                return Err(UpdateError::FreshClamFailed(format!(
                    "freshclam exited with {status}: {detail}"
                )));
            }
            None if started.elapsed() >= FRESHCLAM_TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(UpdateError::FreshClamFailed(
                    "freshclam timed out".to_owned(),
                ));
            }
            None => std::thread::sleep(Duration::from_millis(150)),
        }
    }
}

fn failed_job(channel: UpdateChannel, message: &str) -> UpdateJobSummary {
    UpdateJobSummary {
        id: Uuid::new_v4().to_string(),
        channel,
        version: String::new(),
        state: "failed".to_owned(),
        message: message.to_owned(),
        reboot_required: false,
        timestamp_unix_seconds: now_unix_seconds(),
    }
}

/// Compares two semantic version strings (handling `-alpha.N` pre-release suffixes cleanly).
#[must_use]
pub fn compare_versions(installed: &str, candidate: &str) -> Ordering {
    let a = ParsedVersion::parse(installed);
    let b = ParsedVersion::parse(candidate);
    a.cmp(&b)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedVersion {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Option<(String, u64)>,
}

impl ParsedVersion {
    fn parse(raw: &str) -> Self {
        let trimmed = raw.trim().trim_start_matches(['v', 'V']);
        let (core, pre_str) = match trimmed.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (trimmed, None),
        };
        let mut nums = core.split('.').map(|s| s.parse::<u64>().unwrap_or(0));
        let major = nums.next().unwrap_or(0);
        let minor = nums.next().unwrap_or(0);
        let patch = nums.next().unwrap_or(0);
        let pre = pre_str.map(|p| {
            if let Some((tag, num)) = p.split_once('.') {
                (tag.to_ascii_lowercase(), num.parse::<u64>().unwrap_or(0))
            } else {
                (p.to_ascii_lowercase(), 0)
            }
        });
        Self {
            major,
            minor,
            patch,
            pre,
        }
    }
}

impl Ord for ParsedVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

impl PartialOrd for ParsedVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Parses GitHub release JSON (either `/releases` array or single release object) for installer/checksum metadata.
///
/// # Errors
/// Returns `UpdateError::InvalidPayload` if JSON cannot be parsed or lacks `tag_name`.
pub fn parse_github_release_summary(
    json_body: &str,
    asset_prefix: &str,
    asset_suffix: &str,
) -> Result<ParsedGithubRelease, UpdateError> {
    let val: Value = serde_json::from_str(json_body)
        .map_err(|e| UpdateError::InvalidPayload(format!("Invalid release metadata JSON: {e}")))?;
    let obj = if let Some(arr) = val.as_array() {
        arr.iter()
            .find(|item| !item["draft"].as_bool().unwrap_or(false))
            .ok_or_else(|| UpdateError::InvalidPayload("No published releases found.".to_owned()))?
    } else {
        &val
    };
    let tag = obj["tag_name"].as_str().ok_or_else(|| {
        UpdateError::InvalidPayload("Release payload missing tag_name.".to_owned())
    })?;
    let version = tag.trim_start_matches(['v', 'V']).to_owned();
    let notes = obj["body"].as_str().map(str::to_owned);
    let assets = obj["assets"].as_array();

    let mut primary_asset = None;
    let mut checksums_url = None;
    if let Some(items) = assets {
        for asset in items {
            let Some(name) = asset["name"].as_str() else {
                continue;
            };
            let Some(url) = asset["browser_download_url"].as_str() else {
                continue;
            };
            if (name.eq_ignore_ascii_case("SHA256SUMS.txt")
                || name.eq_ignore_ascii_case("SHA256SUMS"))
                && checksums_url.is_none()
            {
                checksums_url = Some(url.to_owned());
            }
            if primary_asset.is_none()
                && name.starts_with(asset_prefix)
                && name.ends_with(asset_suffix)
            {
                primary_asset = Some((name.to_owned(), url.to_owned(), asset["size"].as_u64()));
            }
        }
    }

    Ok(ParsedGithubRelease {
        version,
        notes,
        asset_name: primary_asset.as_ref().map(|a| a.0.clone()),
        asset_url: primary_asset.as_ref().map(|a| a.1.clone()),
        asset_size_bytes: primary_asset.and_then(|a| a.2),
        checksums_url,
    })
}

fn parse_sha256_for_asset(sums_text: &str, asset_name: &str) -> Option<String> {
    for line in sums_text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            let digest = parts[0];
            let target = parts[1].trim_start_matches('*');
            if digest.len() == 64
                && digest.chars().all(|c| c.is_ascii_hexdigit())
                && target.eq_ignore_ascii_case(asset_name)
            {
                return Some(digest.to_ascii_lowercase());
            }
        }
    }
    None
}

fn check_github_channel(
    channel: UpdateChannel,
    display_name: &str,
    installed_version: Option<String>,
    api_url: &str,
    asset_prefix: &str,
    asset_suffix: &str,
    now: u64,
) -> UpdateChannelStatus {
    match fetch_https_bytes(api_url, MAX_RELEASE_JSON_BYTES, HTTP_CHECK_TIMEOUT_MS) {
        Ok(bytes) => {
            let body = String::from_utf8_lossy(&bytes);
            match parse_github_release_summary(&body, asset_prefix, asset_suffix) {
                Ok(parsed) => {
                    let update_needed = installed_version.as_deref().is_some_and(|cur| {
                        compare_versions(cur, &parsed.version) == Ordering::Less
                    });
                    let expected_sha256 = if update_needed
                        && let (Some(sums_url), Some(asset_name)) = (
                            parsed.checksums_url.as_deref(),
                            parsed.asset_name.as_deref(),
                        )
                        && let Ok(sum_bytes) =
                            fetch_https_bytes(sums_url, MAX_SUMS_BYTES, HTTP_CHECK_TIMEOUT_MS)
                    {
                        parse_sha256_for_asset(&String::from_utf8_lossy(&sum_bytes), asset_name)
                    } else {
                        None
                    };
                    UpdateChannelStatus {
                        channel,
                        display_name: display_name.to_owned(),
                        installed_version,
                        latest_version: Some(parsed.version),
                        last_checked_unix_seconds: Some(now),
                        last_installed_unix_seconds: None,
                        state: if update_needed {
                            ChannelCheckState::UpdateAvailable
                        } else {
                            ChannelCheckState::UpToDate
                        },
                        source: "github-releases".to_owned(),
                        verification_status: "verified-tls".to_owned(),
                        available_size_bytes: parsed.asset_size_bytes,
                        release_notes: parsed.notes,
                        download_url: parsed.asset_url,
                        expected_sha256,
                        error_message: None,
                        rollback_available: false,
                    }
                }
                Err(err) => UpdateChannelStatus {
                    channel,
                    display_name: display_name.to_owned(),
                    installed_version,
                    latest_version: None,
                    last_checked_unix_seconds: Some(now),
                    last_installed_unix_seconds: None,
                    state: ChannelCheckState::CheckFailed,
                    source: "github-releases".to_owned(),
                    verification_status: "parse-error".to_owned(),
                    available_size_bytes: None,
                    release_notes: None,
                    download_url: None,
                    expected_sha256: None,
                    error_message: Some(err.to_string()),
                    rollback_available: false,
                },
            }
        }
        Err(err) => UpdateChannelStatus {
            channel,
            display_name: display_name.to_owned(),
            installed_version,
            latest_version: None,
            last_checked_unix_seconds: Some(now),
            last_installed_unix_seconds: None,
            state: if matches!(err, HttpFetchError::Offline(_)) {
                ChannelCheckState::Offline
            } else {
                ChannelCheckState::CheckFailed
            },
            source: "github-releases".to_owned(),
            verification_status: "unreachable".to_owned(),
            available_size_bytes: None,
            release_notes: None,
            download_url: None,
            expected_sha256: None,
            error_message: Some(err.to_string()),
            rollback_available: false,
        },
    }
}

fn assess_clamav_definitions(
    clamav: Option<&ClamAvScanner>,
    gens: &[UpdateGeneration],
    now: u64,
) -> UpdateChannelStatus {
    let rollback = gens
        .iter()
        .filter(|g| g.channel == UpdateChannel::ClamAv && !g.active)
        .count()
        > 0;
    if let Some(scanner) = clamav
        && let Ok((ver, _)) = scanner.probe()
    {
        let built_at = ver
            .database_built_at
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let is_recent = now.saturating_sub(built_at) <= STALE_DEF_SECONDS;
        let ver_str = format!("{}/{}", ver.engine_version, ver.database_version);
        return UpdateChannelStatus {
            channel: UpdateChannel::ClamAv,
            display_name: "Virus definitions".to_owned(),
            installed_version: Some(ver_str.clone()),
            latest_version: Some(ver_str),
            last_checked_unix_seconds: Some(now),
            last_installed_unix_seconds: Some(built_at),
            state: if is_recent {
                ChannelCheckState::UpToDate
            } else {
                ChannelCheckState::UpdateAvailable
            },
            source: "freshclam".to_owned(),
            verification_status: "verified".to_owned(),
            available_size_bytes: None,
            release_notes: if is_recent {
                None
            } else {
                Some(
                    "Local virus definitions are over 24 hours old; run FreshClam update."
                        .to_owned(),
                )
            },
            download_url: None,
            expected_sha256: None,
            error_message: None,
            rollback_available: rollback,
        };
    }
    let has_freshclam =
        discover_freshclam_executable(discover_clamscan_executable().as_deref()).is_some();
    UpdateChannelStatus {
        channel: UpdateChannel::ClamAv,
        display_name: "Virus definitions".to_owned(),
        installed_version: None,
        latest_version: None,
        last_checked_unix_seconds: Some(now),
        last_installed_unix_seconds: None,
        state: if has_freshclam {
            ChannelCheckState::UpdateAvailable
        } else {
            ChannelCheckState::Unavailable
        },
        source: "local".to_owned(),
        verification_status: if has_freshclam {
            "not-downloaded"
        } else {
            "missing"
        }
        .to_owned(),
        available_size_bytes: None,
        release_notes: None,
        download_url: None,
        expected_sha256: None,
        error_message: Some(if has_freshclam {
            "Virus definition database has not been downloaded yet; click Check & update."
                .to_owned()
        } else {
            "FreshClam and ClamAV virus database are unavailable on this device.".to_owned()
        }),
        rollback_available: rollback,
    }
}

fn assess_bundle_channel(
    channel: UpdateChannel,
    title: &str,
    gens: &[UpdateGeneration],
    app_check: &UpdateChannelStatus,
    now: u64,
) -> UpdateChannelStatus {
    let active = gens.iter().find(|g| g.channel == channel && g.active);
    let rollback = gens.iter().any(|g| g.channel == channel && !g.active);
    let net_offline = app_check.state == ChannelCheckState::Offline;
    UpdateChannelStatus {
        channel,
        display_name: title.to_owned(),
        installed_version: active.map(|g| g.version.clone()),
        latest_version: active.map(|g| g.version.clone()),
        last_checked_unix_seconds: Some(now),
        last_installed_unix_seconds: active.map(|g| g.verified_at_unix_seconds),
        state: if active.is_none() {
            ChannelCheckState::Unavailable
        } else if net_offline {
            ChannelCheckState::Offline
        } else if app_check.state == ChannelCheckState::CheckFailed {
            ChannelCheckState::CheckFailed
        } else {
            ChannelCheckState::UpToDate
        },
        source: active.map_or_else(|| "none".to_owned(), |g| g.source.clone()),
        verification_status: if active.is_some() {
            "verified".to_owned()
        } else {
            "missing".to_owned()
        },
        available_size_bytes: None,
        release_notes: None,
        download_url: None,
        expected_sha256: None,
        error_message: if net_offline {
            app_check.error_message.clone()
        } else {
            None
        },
        rollback_available: rollback,
    }
}

fn record_freshclam_activation(
    storage: &Storage,
    version: &crate::clamav::ClamAvVersion,
    prev_db_version: Option<u32>,
    rollback_available: bool,
) -> Result<UpdateJobSummary, UpdateError> {
    let version_str = format!("{}/{}", version.engine_version, version.database_version);
    let now = now_unix_seconds();
    storage.activate_generation(&UpdateGeneration {
        id: format!("clamAv-{}", version.database_version),
        channel: UpdateChannel::ClamAv,
        version: version_str.clone(),
        signature_version: Some(version.database_version),
        source: "freshclam".to_owned(),
        manifest_hash: format!("cvd:{}", version.database_version),
        verified_at_unix_seconds: now,
        active: true,
    })?;
    storage.invalidate_smart_cache()?;

    let (state, message) = match prev_db_version {
        Some(old) if old == version.database_version => (
            ChannelCheckState::UpToDate,
            format!(
                "Virus definitions are already up to date (database version {})",
                version.database_version
            ),
        ),
        Some(old) => (
            ChannelCheckState::UpdateCompleted,
            format!(
                "Updated virus definitions from version {} to {}",
                old, version.database_version
            ),
        ),
        None => (
            ChannelCheckState::UpdateCompleted,
            format!(
                "Installed ClamAV definitions database version {}",
                version.database_version
            ),
        ),
    };

    let _ = storage.upsert_channel_state(&UpdateChannelStatus {
        channel: UpdateChannel::ClamAv,
        display_name: "Virus definitions".to_owned(),
        installed_version: Some(version_str.clone()),
        latest_version: Some(version_str.clone()),
        last_checked_unix_seconds: Some(now),
        last_installed_unix_seconds: Some(now),
        state,
        source: "freshclam".to_owned(),
        verification_status: "verified".to_owned(),
        available_size_bytes: None,
        release_notes: None,
        download_url: None,
        expected_sha256: None,
        error_message: None,
        rollback_available,
    });

    let job = UpdateJobSummary {
        id: Uuid::new_v4().to_string(),
        channel: UpdateChannel::ClamAv,
        version: version_str,
        state: "succeeded".to_owned(),
        message,
        reboot_required: false,
        timestamp_unix_seconds: now,
    };
    storage.record_update_job(&job)?;
    Ok(job)
}

fn build_five_channel_statuses(
    all_gens: &[UpdateGeneration],
    active_gens: &[UpdateGeneration],
    persisted: &[UpdateChannelStatus],
    probed_clam: Option<&crate::clamav::ClamAvVersion>,
) -> Vec<UpdateChannelStatus> {
    let ordered = [
        (UpdateChannel::Application, "ShieldPlus application"),
        (UpdateChannel::ClamAvEngine, "ClamAV engine"),
        (UpdateChannel::ClamAv, "Virus definitions"),
        (UpdateChannel::YaraRules, "YARA rules"),
        (UpdateChannel::ThreatFeed, "Threat intelligence"),
    ];
    let clam_engine_installed = probed_clam
        .map(|v| v.engine_version.clone())
        .or_else(|| discover_clamscan_executable().and_then(|p| probe_clamscan_engine_version(&p)));

    ordered
        .into_iter()
        .map(|(channel, title)| {
            build_single_channel_status(
                channel,
                title,
                all_gens,
                active_gens,
                persisted,
                probed_clam,
                clam_engine_installed.as_deref(),
            )
        })
        .collect()
}

fn build_single_channel_status(
    channel: UpdateChannel,
    title: &str,
    all_gens: &[UpdateGeneration],
    active_gens: &[UpdateGeneration],
    persisted: &[UpdateChannelStatus],
    probed_clam: Option<&crate::clamav::ClamAvVersion>,
    clam_engine_installed: Option<&str>,
) -> UpdateChannelStatus {
    let stored = persisted.iter().find(|p| p.channel == channel).cloned();
    let rollback = all_gens.iter().any(|g| g.channel == channel && !g.active);
    let active = active_gens.iter().find(|g| g.channel == channel);

    let (installed_version, installed_at, source, verification_status) = match channel {
        UpdateChannel::Application => (
            Some(env!("CARGO_PKG_VERSION").to_owned()),
            stored.as_ref().and_then(|s| s.last_installed_unix_seconds),
            "installed".to_owned(),
            "verified".to_owned(),
        ),
        UpdateChannel::ClamAvEngine => (
            clam_engine_installed.map(str::to_owned),
            None,
            if clam_engine_installed.is_some() {
                "local".to_owned()
            } else {
                "unavailable".to_owned()
            },
            if clam_engine_installed.is_some() {
                "verified".to_owned()
            } else {
                "missing".to_owned()
            },
        ),
        UpdateChannel::ClamAv => (
            probed_clam
                .map(|v| format!("{}/{}", v.engine_version, v.database_version))
                .or_else(|| active.map(|g| g.version.clone())),
            probed_clam
                .map(|v| {
                    v.database_built_at
                        .duration_since(UNIX_EPOCH)
                        .map_or(0, |d| d.as_secs())
                })
                .or_else(|| active.map(|g| g.verified_at_unix_seconds)),
            active.map_or_else(|| "local".to_owned(), |g| g.source.clone()),
            if probed_clam.is_some() || active.is_some() {
                "verified".to_owned()
            } else {
                "missing".to_owned()
            },
        ),
        UpdateChannel::YaraRules | UpdateChannel::ThreatFeed | UpdateChannel::VulnerabilityFeed => {
            (
                active.map(|g| g.version.clone()),
                active.map(|g| g.verified_at_unix_seconds),
                active.map_or_else(|| "none".to_owned(), |g| g.source.clone()),
                if active.is_some() {
                    "verified".to_owned()
                } else {
                    "missing".to_owned()
                },
            )
        }
    };

    match stored {
        Some(mut s) => {
            title.clone_into(&mut s.display_name);
            s.installed_version = installed_version.or(s.installed_version);
            if installed_at.is_some() {
                s.last_installed_unix_seconds = installed_at;
            }
            s.rollback_available = rollback;
            if channel == UpdateChannel::Application
                && let (Some(cur), Some(latest)) = (&s.installed_version, &s.latest_version)
                && compare_versions(cur, latest) != Ordering::Less
            {
                s.state = ChannelCheckState::UpToDate;
            }
            s
        }
        None => UpdateChannelStatus {
            channel,
            display_name: title.to_owned(),
            installed_version: installed_version.clone(),
            latest_version: None,
            last_checked_unix_seconds: None,
            last_installed_unix_seconds: installed_at,
            state: if installed_version.is_none()
                && matches!(channel, UpdateChannel::ClamAvEngine | UpdateChannel::ClamAv)
            {
                ChannelCheckState::Unavailable
            } else {
                ChannelCheckState::NeverChecked
            },
            source,
            verification_status,
            available_size_bytes: None,
            release_notes: None,
            download_url: None,
            expected_sha256: None,
            error_message: None,
            rollback_available: rollback,
        },
    }
}

fn derive_overall_state(channels: &[UpdateChannelStatus]) -> ChannelCheckState {
    if channels
        .iter()
        .any(|c| c.state == ChannelCheckState::UpdateAvailable)
    {
        return ChannelCheckState::UpdateAvailable;
    }
    if channels
        .iter()
        .any(|c| c.state == ChannelCheckState::RestartRequired)
    {
        return ChannelCheckState::RestartRequired;
    }
    if channels
        .iter()
        .any(|c| c.state == ChannelCheckState::Offline)
    {
        return ChannelCheckState::Offline;
    }
    if channels.iter().any(|c| {
        matches!(
            c.state,
            ChannelCheckState::CheckFailed | ChannelCheckState::UpdateFailed
        )
    }) {
        return ChannelCheckState::CheckFailed;
    }
    if channels.iter().all(|c| {
        matches!(
            c.state,
            ChannelCheckState::UpToDate
                | ChannelCheckState::UpdateCompleted
                | ChannelCheckState::Unavailable
        )
    }) && channels.iter().any(|c| {
        matches!(
            c.state,
            ChannelCheckState::UpToDate | ChannelCheckState::UpdateCompleted
        )
    }) {
        return ChannelCheckState::UpToDate;
    }
    ChannelCheckState::NeverChecked
}

fn now_unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
