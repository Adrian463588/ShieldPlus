use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use shieldplus_contracts::scan::{
    UpdateChannel, UpdateGeneration, UpdateJobSummary, UpdateStatusOverview,
};
use shieldplus_storage::{Storage, StorageError};
use thiserror::Error;
use uuid::Uuid;

use crate::{
    YaraScanner,
    bundles::{
        BundleError, BundleVerifier, ThreatDomainFeed, VulnAdvisoryFeed, canonical_channel_tag,
        sha256_bytes_hex,
    },
    clamav::{ClamAvScanner, discover_freshclam_executable, has_clamav_database_files},
};

const FRESHCLAM_TIMEOUT: Duration = Duration::from_secs(180);
const MAX_OUTPUT_BYTES: usize = 16_384;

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
            .ok_or_else(|| {
                UpdateError::EngineUnavailable(
                    "ClamAV scanner binary missing to verify staged signatures.".to_owned(),
                )
            })?;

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

        let version_str = format!("{}/{}", version.engine_version, version.database_version);
        storage.activate_generation(&UpdateGeneration {
            id: format!("clamAv-{}", version.database_version),
            channel: UpdateChannel::ClamAv,
            version: version_str.clone(),
            signature_version: Some(version.database_version),
            source: "freshclam".to_owned(),
            manifest_hash: format!("cvd:{}", version.database_version),
            verified_at_unix_seconds: now_unix_seconds(),
            active: true,
        })?;
        storage.invalidate_smart_cache()?;

        let job = UpdateJobSummary {
            id: Uuid::new_v4().to_string(),
            channel: UpdateChannel::ClamAv,
            version: version_str,
            state: "succeeded".to_owned(),
            message: format!(
                "Updated ClamAV signatures to database version {}",
                version.database_version
            ),
            reboot_required: false,
            timestamp_unix_seconds: now_unix_seconds(),
        };
        storage.record_update_job(&job)?;
        Ok(job)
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

    /// Builds update status overview from verified storage records and live `ClamAV` probe.
    ///
    /// # Errors
    /// Returns storage query errors if any.
    pub fn overview(
        &self,
        storage: &Storage,
        clamav: Option<&ClamAvScanner>,
    ) -> Result<UpdateStatusOverview, UpdateError> {
        let mut active_generations: Vec<UpdateGeneration> = storage
            .list_generations()?
            .into_iter()
            .filter(|g| g.active)
            .collect();
        if let Some(scanner) = clamav
            && let Ok((ver, _)) = scanner.probe()
        {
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
        let recent_jobs = storage.list_update_jobs()?;
        let freshclam_available =
            discover_freshclam_executable(clamav.map(ClamAvScanner::executable)).is_some();
        Ok(UpdateStatusOverview {
            generations: active_generations,
            recent_jobs,
            freshclam_available,
            offline_mode_note: "Signed offline update bundles and FreshClam verification operate locally without mandatory cloud telemetry.".to_owned(),
        })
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
        UpdateChannel::ClamAv | UpdateChannel::Application => {}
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

fn now_unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
