use std::{
    borrow::Cow,
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use shieldplus_contracts::{
    CapabilityState, CapabilityStatus,
    protection::{ResourceProfile, ServiceConnectionState},
    scan::{
        EngineStatus, EngineStatusState, QuarantineItem, RuntimeStatus, ScanJobStatus, ScanMode,
        ScanProgress, ScanReport, ScanRequest, ScanVerdict,
    },
    utilities::ShredPreview,
};
use shieldplus_scanner::{
    YaraScanner,
    clamav::ClamAvScanner,
    pipeline::{PipelineConfig, resolve_scan_targets, run_scan_pipeline},
    quarantine::QuarantineManager,
    updater::UpdateManager,
};
use shieldplus_storage::Storage;
use shieldplus_windows::{
    network::query_firewall_profiles, pipe::is_current_process_admin,
    system::query_power_and_gaming_state,
};
use uuid::Uuid;

use crate::config::{ServiceConfig, ServiceRuntimeMode};

const MAX_CONCURRENT_SCANS: usize = 4;

#[derive(Debug, Clone)]
pub struct ActiveScanHandle {
    pub job_id: String,
    pub dedup_key: String,
    pub progress: ScanProgress,
    pub paused: Arc<AtomicBool>,
    pub cancelled: Arc<AtomicBool>,
}

#[must_use]
pub const fn is_active_scan_status(status: ScanJobStatus) -> bool {
    matches!(
        status,
        ScanJobStatus::Queued
            | ScanJobStatus::Preparing
            | ScanJobStatus::Running
            | ScanJobStatus::Pausing
            | ScanJobStatus::Paused
            | ScanJobStatus::Resuming
            | ScanJobStatus::Cancelling
    )
}

#[derive(Debug, Default)]
pub struct MonitorTelemetry {
    pub active: bool,
    pub watched_paths: Vec<String>,
    pub queued_events: u64,
    pub processed_events: u64,
    pub overflow_reconciliations: u64,
    pub coverage_gap: bool,
    pub last_event_unix_seconds: Option<u64>,
    pub recent_burst_events: Vec<(u64, String, String)>,
}

pub type CleanupPreviewEntry = (
    u64,
    HashMap<String, Vec<(PathBuf, shieldplus_windows::fs::CleanupFileIdentity)>>,
);

#[derive(Debug, Default)]
pub struct CachedPreviewState {
    pub cleanup_preview: Option<(String, CleanupPreviewEntry)>,
    pub shred_previews: HashMap<String, (u64, ShredPreview)>,
}

/// Shared service runtime state owning SQLite persistence, quarantine vault, update manager,
/// active scan handles, and background monitor telemetry.
pub struct ServiceContext {
    pub config: ServiceConfig,
    pub storage: Storage,
    pub quarantine: QuarantineManager,
    pub updater: UpdateManager,
    pub shutdown: Arc<AtomicBool>,
    pub active_scans: Mutex<Vec<ActiveScanHandle>>,
    pub monitor: Mutex<MonitorTelemetry>,
    pub(crate) monitoring_policy_gate: Mutex<()>,
    pub previews: Mutex<CachedPreviewState>,
    pub cleanup_gate: Mutex<()>,
    pub recent_errors: Mutex<Vec<String>>,
    watcher_control: Mutex<Option<WatcherGroup>>,
    _profile_lock: File,
}

fn acquire_profile_lock(data_dir: &Path) -> Result<File, String> {
    let lock_path = data_dir.join("service.lock");
    let mut opts = OpenOptions::new();
    opts.read(true).write(true).create(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.share_mode(0);
    }
    let mut lock = opts.open(&lock_path).map_err(|err| {
        format!(
            "Another ShieldPlus service process already owns data directory {}. Stop the existing ShieldPlus process before starting another instance against this profile ({err}).",
            data_dir.display()
        )
    })?;
    let _ = lock.set_len(0);
    let _ = writeln!(
        lock,
        "pid={}\nversion={}",
        std::process::id(),
        env!("CARGO_PKG_VERSION")
    );
    Ok(lock)
}

struct WatcherGroup {
    stop_flag: Arc<AtomicBool>,
    handles: Vec<std::thread::JoinHandle<()>>,
}

impl ServiceContext {
    /// Opens SQLite storage, recovers interrupted quarantine journals, and loads bundled signed assets.
    ///
    /// # Errors
    /// Returns an error string if critical data directories or SQLite initialization fails.
    pub fn open(config: ServiceConfig) -> Result<Self, String> {
        fs::create_dir_all(&config.data_dir)
            .map_err(|e| format!("Failed creating service data directory: {e}"))?;
        let profile_lock = acquire_profile_lock(&config.data_dir)?;
        let db_path = config.data_dir.join("shieldplus.db");
        let storage =
            Storage::open(&db_path).map_err(|e| format!("Failed opening SQLite storage: {e}"))?;
        let quarantine = QuarantineManager::new(config.data_dir.join("vault"))
            .map_err(|e| format!("Failed initializing quarantine vault: {e}"))?;
        let _ = quarantine.recover_pending_journals(&storage);

        let updater = UpdateManager::new(&config.data_dir)
            .map_err(|e| format!("Failed initializing update manager: {e}"))?;
        if let Some(res_dir) = &config.resource_dir {
            let _ = updater.bootstrap_bundled_resources(res_dir, &storage);
        }

        Ok(Self {
            config,
            storage,
            quarantine,
            updater,
            shutdown: Arc::new(AtomicBool::new(false)),
            active_scans: Mutex::new(Vec::new()),
            monitor: Mutex::new(MonitorTelemetry::default()),
            monitoring_policy_gate: Mutex::new(()),
            previews: Mutex::new(CachedPreviewState::default()),
            cleanup_gate: Mutex::new(()),
            recent_errors: Mutex::new(Vec::new()),
            watcher_control: Mutex::new(None),
            _profile_lock: profile_lock,
        })
    }

    pub fn record_error(&self, err: &str) {
        if let Ok(mut guard) = self.recent_errors.lock() {
            guard.insert(0, err.to_owned());
            guard.truncate(20);
        }
    }

    pub fn log_event(&self, category: &str, severity: &str, title: &str, summary: &str) {
        let corr = Uuid::new_v4().to_string();
        if let Err(err) = self
            .storage
            .record_event(category, severity, title, summary, &corr, summary)
        {
            self.record_error(&format!("Failed recording activity event: {err}"));
        }
    }

    pub fn push_notification(&self, severity: &str, title: &str, body: &str, action_route: &str) {
        if let Err(err) = self
            .storage
            .push_notification(severity, title, body, action_route)
        {
            self.record_error(&format!("Failed pushing notification: {err}"));
        }
    }

    #[must_use]
    pub fn discover_clamav(&self) -> Option<ClamAvScanner> {
        let managed = self.updater.clamav_db_dir();
        ClamAvScanner::discover_installed(Some(&managed), Duration::from_mins(20))
            .ok()
            .flatten()
    }

    #[must_use]
    pub fn load_yara(&self) -> Option<(YaraScanner, String)> {
        self.updater.load_active_yara(&self.storage).ok().flatten()
    }

    #[must_use]
    pub fn effective_resource_profile(&self) -> (ResourceProfile, Option<bool>, bool) {
        let configured = self
            .storage
            .get_settings()
            .map_or(ResourceProfile::Balanced, |s| s.resource_profile);
        let (on_battery, fullscreen) = query_power_and_gaming_state();
        let active_profile = if configured == ResourceProfile::Gaming || fullscreen {
            ResourceProfile::Gaming
        } else if configured == ResourceProfile::Battery || on_battery == Some(true) {
            ResourceProfile::Battery
        } else {
            configured
        };
        (active_profile, on_battery, fullscreen)
    }

    /// Computes live `RuntimeStatus` directly from engine probes, service mode, and Windows firewall.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn runtime_status(&self) -> RuntimeStatus {
        let clamav_scanner = self.discover_clamav();
        let clamav = match clamav_scanner.as_ref().map(ClamAvScanner::probe) {
            Some(Ok((ver, true))) => EngineStatus {
                state: EngineStatusState::Available,
                version: Some(ver.engine_version),
                signature_version: Some(ver.database_version),
                built_at_unix_seconds: ver
                    .database_built_at
                    .duration_since(UNIX_EPOCH)
                    .ok()
                    .map(|d| d.as_secs()),
                reason: "ClamAV engine and fresh signatures ready.".to_owned(),
            },
            Some(Ok((ver, false))) => EngineStatus {
                state: EngineStatusState::Stale,
                version: Some(ver.engine_version),
                signature_version: Some(ver.database_version),
                built_at_unix_seconds: ver
                    .database_built_at
                    .duration_since(UNIX_EPOCH)
                    .ok()
                    .map(|d| d.as_secs()),
                reason: "ClamAV signatures are older than 7 days; run FreshClam update.".to_owned(),
            },
            Some(Err(err)) => EngineStatus {
                state: EngineStatusState::Error,
                version: None,
                signature_version: None,
                built_at_unix_seconds: None,
                reason: format!("ClamAV probe failed: {err}"),
            },
            None => EngineStatus {
                state: EngineStatusState::Unavailable,
                version: None,
                signature_version: None,
                built_at_unix_seconds: None,
                reason: "ClamAV engine or signature database is not installed.".to_owned(),
            },
        };

        let yara_gen = self.load_yara().map(|(_, gen_id)| gen_id);
        let yara_x = if let Some(gen_id) = yara_gen {
            EngineStatus {
                state: EngineStatusState::Available,
                version: Some(gen_id),
                signature_version: None,
                built_at_unix_seconds: None,
                reason: "Compiled active YARA-X ruleset loaded.".to_owned(),
            }
        } else {
            EngineStatus {
                state: EngineStatusState::Unavailable,
                version: None,
                signature_version: None,
                built_at_unix_seconds: None,
                reason: "No verified YARA-X ruleset loaded.".to_owned(),
            }
        };

        let monitoring_active = self.monitor.lock().is_ok_and(|m| m.active);
        let usb_ready = !self.shutdown.load(Ordering::Relaxed);
        let fw_profiles = query_firewall_profiles();
        let firewall_active = if fw_profiles.iter().any(|p| p.enabled == Some(true)) {
            Some(true)
        } else if fw_profiles.iter().all(|p| p.enabled == Some(false)) {
            Some(false)
        } else {
            None
        };

        let (resource_profile, _, _) = self.effective_resource_profile();

        let service_connection = match self.config.mode {
            ServiceRuntimeMode::ScmService => ServiceConnectionState::ScmRunning,
            ServiceRuntimeMode::LocalSession | ServiceRuntimeMode::IsolatedTest => {
                ServiceConnectionState::LocalSession
            }
        };

        let windows_service = EngineStatus {
            state: EngineStatusState::Available,
            version: Some(self.config.mode.as_str().to_owned()),
            signature_version: None,
            built_at_unix_seconds: None,
            reason: match self.config.mode {
                ServiceRuntimeMode::ScmService => {
                    "ShieldPlus Windows service running under LocalService.".to_owned()
                }
                ServiceRuntimeMode::LocalSession => {
                    "Local protection service running for the current Windows session.".to_owned()
                }
                ServiceRuntimeMode::IsolatedTest => {
                    "Isolated ShieldPlus test service running.".to_owned()
                }
            },
        };

        let protection = match (clamav.state, yara_x.state, monitoring_active) {
            (EngineStatusState::Available, EngineStatusState::Available, true) => {
                CapabilityStatus {
                    state: CapabilityState::Healthy,
                    reason: Cow::Borrowed(
                        "Dual scan engines and user-mode folder monitoring are active.",
                    ),
                }
            }
            (
                EngineStatusState::Available | EngineStatusState::Stale,
                EngineStatusState::Available,
                _,
            )
            | (EngineStatusState::Unavailable, EngineStatusState::Available, true) => {
                CapabilityStatus {
                    state: CapabilityState::Degraded,
                    reason: Cow::Borrowed(
                        "Core scanning is active, while real-time monitoring or fresh ClamAV coverage needs attention.",
                    ),
                }
            }
            _ => CapabilityStatus {
                state: CapabilityState::Disabled,
                reason: Cow::Borrowed("Monitoring is off or scan engines are incomplete."),
            },
        };

        RuntimeStatus {
            protection,
            clamav,
            yara_x,
            windows_service,
            service_connection,
            monitoring_active,
            usb_protection_ready: usb_ready,
            firewall_active,
            resource_profile,
            service_version: Some(env!("CARGO_PKG_VERSION").to_owned()),
            service_elevated: is_current_process_admin(),
        }
    }

    /// Returns all currently active or finalizing scan progress entries.
    ///
    /// # Errors
    /// Returns an error if the active scan mutex is poisoned.
    pub fn list_active_scans(&self) -> Result<Vec<ScanProgress>, String> {
        let guard = self
            .active_scans
            .lock()
            .map_err(|_| "Scan mutex poisoned".to_owned())?;
        Ok(guard.iter().map(|h| h.progress.clone()).collect())
    }

    /// Returns the most relevant primary active scan for backward-compatible single-slot callers.
    ///
    /// # Errors
    /// Returns an error if the active scan mutex is poisoned.
    pub fn primary_active_scan(&self) -> Result<Option<ScanProgress>, String> {
        let guard = self
            .active_scans
            .lock()
            .map_err(|_| "Scan mutex poisoned".to_owned())?;
        Ok(guard.first().map(|h| h.progress.clone()))
    }

    /// Launches a bounded background scan job (up to 4 concurrent non-duplicate scans).
    ///
    /// # Errors
    /// Returns an error string if the same scan targets are already active or the worker pool is full.
    pub fn start_background_scan(
        self: &Arc<Self>,
        request: ScanRequest,
    ) -> Result<ScanProgress, String> {
        let resolved_targets = resolve_scan_targets(&request);
        let dedup_key = build_scan_dedup_key(request.mode, &resolved_targets);

        let mut active_guard = self
            .active_scans
            .lock()
            .map_err(|_| "Scan mutex poisoned".to_owned())?;
        active_guard.retain(|h| is_active_scan_status(h.progress.status));

        if let Some(existing) = active_guard.iter().find(|h| h.dedup_key == dedup_key) {
            return Ok(existing.progress.clone());
        }
        if active_guard.len() >= MAX_CONCURRENT_SCANS {
            return Err(format!(
                "Maximum concurrent scans ({MAX_CONCURRENT_SCANS}) reached. Wait or cancel a running scan."
            ));
        }

        let job_id = format!("scan-{}", Uuid::new_v4());
        let initial = ScanProgress {
            job_id: job_id.clone(),
            status: ScanJobStatus::Queued,
            status_detail: Some("Starting scan worker...".to_owned()),
            mode: request.mode,
            current_path: None,
            scanned_files: 0,
            files_discovered: 0,
            files_analyzed: 0,
            skipped_files: 0,
            detected_files: 0,
            quarantined_files: 0,
            failed_quarantines: 0,
            error_files: 0,
            cached_files: 0,
            total_files: None,
            started_at_unix_seconds: now_unix_seconds(),
            targets: resolved_targets,
            engine_label: Some("Initializing".to_owned()),
        };
        let paused = Arc::new(AtomicBool::new(false));
        let cancelled = Arc::new(AtomicBool::new(false));

        active_guard.push(ActiveScanHandle {
            job_id: job_id.clone(),
            dedup_key,
            progress: initial.clone(),
            paused: Arc::clone(&paused),
            cancelled: Arc::clone(&cancelled),
        });
        drop(active_guard);

        let ctx = Arc::clone(self);
        let jid = job_id.clone();
        if let Err(err) = std::thread::Builder::new()
            .name(format!("scan-{jid}"))
            .spawn(move || {
                ctx.execute_scan_job(&jid, &request, &paused, &cancelled);
            })
        {
            if let Ok(mut guard) = self.active_scans.lock() {
                guard.retain(|h| h.job_id != job_id);
            }
            return Err(format!("Failed spawning scan worker: {err}"));
        }

        Ok(initial)
    }

    #[allow(clippy::too_many_lines)]
    pub fn execute_scan_job(
        &self,
        job_id: &str,
        request: &ScanRequest,
        paused: &Arc<AtomicBool>,
        cancelled: &Arc<AtomicBool>,
    ) -> ScanReport {
        struct ActiveScanCleanupGuard<'a> {
            active_scans: &'a Mutex<Vec<ActiveScanHandle>>,
            job_id: String,
        }
        impl Drop for ActiveScanCleanupGuard<'_> {
            fn drop(&mut self) {
                if let Ok(mut guard) = self.active_scans.lock() {
                    guard.retain(|h| h.job_id != self.job_id);
                }
            }
        }
        let _cleanup_guard = ActiveScanCleanupGuard {
            active_scans: &self.active_scans,
            job_id: job_id.to_owned(),
        };

        let clamav = self.discover_clamav();
        let loaded_yara = self.load_yara();
        let yara_ref = loaded_yara.as_ref().map(|(s, _)| s);
        let yara_gen = loaded_yara.as_ref().map(|(_, g)| g.clone());

        let clamav_sig = clamav.as_ref().and_then(|c| c.probe().ok()).map_or_else(
            || "none".to_owned(),
            |(v, _)| v.database_version.to_string(),
        );
        let exc_rev = self.storage.policy_revision("exclusions_rev").unwrap_or(1);
        let yara_tag = yara_gen.as_deref().unwrap_or("none");

        let (profile, _, _) = self.effective_resource_profile();
        let pause_poll_interval =
            if matches!(profile, ResourceProfile::Battery | ResourceProfile::Gaming) {
                Duration::from_millis(120)
            } else {
                Duration::from_millis(25)
            };

        let config = PipelineConfig {
            data_dir: self.config.data_dir.clone(),
            vault_dir: self.quarantine.vault_dir().to_path_buf(),
            generation_key: format!("yara={yara_tag};clamav={clamav_sig};exc={exc_rev}"),
            yara_generation: yara_gen,
            pause_poll_interval,
        };

        let combined_cancel = Arc::new(AtomicBool::new(false));
        let cancel_handle = Arc::clone(cancelled);
        let shutdown_handle = Arc::clone(&self.shutdown);
        let mut report = run_scan_pipeline(
            job_id,
            request,
            &config,
            &self.storage,
            yara_ref,
            clamav.as_ref(),
            paused,
            &combined_cancel,
            |progress| {
                if cancel_handle.load(Ordering::Relaxed) || shutdown_handle.load(Ordering::Relaxed)
                {
                    combined_cancel.store(true, Ordering::Relaxed);
                }
                if let Ok(mut guard) = self.active_scans.lock()
                    && let Some(slot) = guard.iter_mut().find(|h| h.job_id == job_id)
                {
                    slot.progress = progress;
                }
            },
        );

        let now = now_unix_seconds();
        if let Ok(settings) = self.storage.get_settings()
            && settings.auto_quarantine
            && !report.findings.is_empty()
        {
            let (quarantined_files, failed_quarantines) = self.auto_quarantine_findings(&report);
            report.quarantined_files = quarantined_files;
            report.failed_quarantines = failed_quarantines;
        }

        if let Err(err) = self.storage.save_scan_report(&report, now) {
            self.record_error(&format!("Failed saving scan report {job_id}: {err}"));
        }
        self.record_report_correlations(&report, now);

        if report.verdict == ScanVerdict::Detected {
            self.push_notification(
                "high",
                "Threat detected during scan",
                &format!(
                    "{} file(s) matched detection signatures in {:?} scan ({} quarantined).",
                    report.detected_files, report.mode, report.quarantined_files
                ),
                "/scan",
            );
        }

        let sev = match report.verdict {
            ScanVerdict::Detected => "high",
            ScanVerdict::Unknown => "medium",
            ScanVerdict::Clean => "info",
        };
        self.log_event(
            "scan",
            sev,
            &format!("{:?} scan finished ({:?})", report.mode, report.verdict),
            &format!(
                "Scanned {} files, detected {}, quarantined {}, skipped {}, errors {}.",
                report.scanned_files,
                report.detected_files,
                report.quarantined_files,
                report.skipped_files,
                report.error_files
            ),
        );

        if let Ok(mut guard) = self.active_scans.lock() {
            guard.retain(|h| h.job_id != job_id);
        }
        report
    }

    fn record_report_correlations(&self, report: &ScanReport, now: u64) {
        for finding in &report.findings {
            let eng = match finding.engine {
                shieldplus_contracts::scan::ScanEngine::ClamAv => "clamAv",
                shieldplus_contracts::scan::ScanEngine::YaraX => "yaraX",
            };
            let _ = self.storage.record_correlated_finding(
                &finding.path,
                finding.sha256.as_deref(),
                eng,
                &finding.signature,
                "high",
                now,
            );
        }
    }

    fn auto_quarantine_findings(&self, report: &ScanReport) -> (u64, u64) {
        let mut processed = Vec::new();
        let mut quarantined_count = 0_u64;
        let mut failed_count = 0_u64;
        for finding in &report.findings {
            let lower = finding.path.to_ascii_lowercase();
            if processed.contains(&lower) {
                continue;
            }
            processed.push(lower);
            let p = PathBuf::from(&finding.path);
            if p.is_file() {
                let res: Result<QuarantineItem, _> = self.quarantine.quarantine_file(
                    &self.storage,
                    &p,
                    finding.engine,
                    &finding.signature,
                );
                match res {
                    Ok(item) => {
                        quarantined_count += 1;
                        self.log_event(
                            "quarantine",
                            "high",
                            "Threat automatically quarantined",
                            &format!("Isolated {} ({})", item.original_path, finding.signature),
                        );
                    }
                    Err(err) => {
                        failed_count += 1;
                        self.record_error(&format!(
                            "Auto-quarantine failed for {}: {err}",
                            finding.path
                        ));
                    }
                }
            }
        }
        (quarantined_count, failed_count)
    }

    /// Starts or replaces background `ReadDirectoryChangesW` watchers.
    pub fn set_watchers(&self, group: Option<(Arc<AtomicBool>, Vec<std::thread::JoinHandle<()>>)>) {
        if let Ok(mut guard) = self.watcher_control.lock() {
            if let Some(old) = guard.take() {
                old.stop_flag.store(true, Ordering::Relaxed);
                for handle in old.handles {
                    let _ = handle.join();
                }
            }
            if let Some((stop_flag, handles)) = group {
                *guard = Some(WatcherGroup { stop_flag, handles });
            }
        }
    }
}

#[must_use]
pub fn now_unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[must_use]
pub fn default_watch_paths() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        let base = PathBuf::from(profile);
        for sub in ["Downloads", "Desktop"] {
            let p = base.join(sub);
            if p.is_dir() {
                dirs.push(p);
            }
        }
    }
    if dirs.is_empty() {
        dirs.push(std::env::temp_dir());
    }
    dirs
}

/// Converts a `ScanMode` into lowercase readable label for events.
#[must_use]
pub fn mode_label(mode: ScanMode) -> &'static str {
    match mode {
        ScanMode::Quick => "Quick",
        ScanMode::Full => "Full",
        ScanMode::Custom => "Custom",
        ScanMode::Smart => "Smart",
        ScanMode::Removable => "Removable",
        ScanMode::Scheduled => "Scheduled",
        ScanMode::Realtime => "Real-time",
    }
}

fn build_scan_dedup_key(mode: ScanMode, targets: &[String]) -> String {
    let mut normalized: Vec<String> = targets
        .iter()
        .map(|t| t.trim().to_ascii_lowercase())
        .collect();
    normalized.sort();
    normalized.dedup();
    format!("{}|{}", mode_label(mode), normalized.join(";"))
}
