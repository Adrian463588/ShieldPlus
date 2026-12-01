use std::{
    collections::{HashMap, HashSet},
    env,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use shieldplus_contracts::scan::{
    EngineOutcome, ExclusionEntry, ExclusionKind, ScanEngine, ScanFinding, ScanIssue,
    ScanIssueKind, ScanJobStatus, ScanMode, ScanProgress, ScanReport, ScanRequest, ScanVerdict,
};
use shieldplus_storage::{SmartCacheRecord, Storage};
use shieldplus_windows::fs::{
    FileIdentity, enumerate_fixed_drives, inspect_file_identity, is_reparse_point,
};
use uuid::Uuid;

use crate::{
    YaraScanner,
    bundles::{sha256_bytes_hex, sha256_file_hex},
    clamav::{ClamAvScanner, ScanTermination},
};

const MAX_YARA_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_FINDINGS_CAP: usize = 200;
const MAX_ISSUES_CAP: usize = 200;

#[derive(Debug, Clone)]
pub struct PipelineConfig {
    pub data_dir: PathBuf,
    pub vault_dir: PathBuf,
    pub generation_key: String,
    pub yara_generation: Option<String>,
    pub pause_poll_interval: Duration,
}

#[derive(Debug, Clone)]
struct CandidateFile {
    path: PathBuf,
    path_str: String,
    identity: FileIdentity,
    sha256: String,
}

/// Resolves standard high-risk Windows user targets for Quick Scan when none are explicitly passed.
#[must_use]
pub fn default_quick_scan_targets() -> Vec<String> {
    let mut targets = Vec::new();
    if let Some(profile) = env::var_os("USERPROFILE") {
        let base = PathBuf::from(profile);
        for sub in ["Downloads", "Desktop", "Documents"] {
            let candidate = base.join(sub);
            if candidate.is_dir() {
                targets.push(candidate.to_string_lossy().into_owned());
            }
        }
    }
    if let Some(temp) = env::var_os("TEMP") {
        let temp_path = PathBuf::from(temp);
        if temp_path.is_dir() {
            targets.push(temp_path.to_string_lossy().into_owned());
        }
    }
    if let Some(appdata) = env::var_os("APPDATA") {
        let startup = PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Startup");
        if startup.is_dir() {
            targets.push(startup.to_string_lossy().into_owned());
        }
    }
    let mut dedup = HashSet::new();
    targets.retain(|t| dedup.insert(t.to_ascii_lowercase()));
    targets
}

/// Resolves real target paths for any `ScanRequest` without fabricating virtual paths.
#[must_use]
pub fn resolve_scan_targets(request: &ScanRequest) -> Vec<String> {
    if !request.targets.is_empty() {
        return request.targets.clone();
    }
    match request.mode {
        ScanMode::Quick => default_quick_scan_targets(),
        ScanMode::Full => enumerate_fixed_drives()
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect(),
        _ => Vec::new(),
    }
}

/// Runs integrated YARA-X + `ClamAV` scanning with Smart Cache, exclusions, pause/cancel, and reparse guards.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
pub fn run_scan_pipeline(
    job_id: &str,
    request: &ScanRequest,
    config: &PipelineConfig,
    storage: &Storage,
    yara: Option<&YaraScanner>,
    clamav: Option<&ClamAvScanner>,
    paused: &AtomicBool,
    cancelled: &AtomicBool,
    mut on_progress: impl FnMut(ScanProgress),
) -> ScanReport {
    let started_at = now_unix_seconds();
    let targets = resolve_scan_targets(request);
    let exclusions = storage.list_exclusions().unwrap_or_default();
    let use_cache = request.use_smart_cache || request.mode == ScanMode::Smart;

    let mut acc = ScanAccumulator::new(job_id, request.mode);

    if targets.is_empty() {
        acc.error_files += 1;
        acc.push_issue(
            ScanIssueKind::Error,
            None,
            "No existing scan targets were configured or discovered.",
        );
        return acc.into_report(
            ScanJobStatus::Failed,
            EngineOutcome::Unavailable,
            EngineOutcome::Unavailable,
            None,
            None,
            None,
            config.yara_generation.clone(),
            targets,
            started_at,
        );
    }

    let discovered = collect_candidate_paths(
        &targets,
        config,
        &exclusions,
        &mut acc,
        paused,
        cancelled,
        &mut on_progress,
    );

    let total_files = discovered.len() as u64;
    let mut scan_queue = Vec::new();
    let mut yara_detected_paths = HashSet::new();

    for path in discovered {
        if wait_if_paused_or_cancelled(paused, cancelled, config.pause_poll_interval, || {
            acc.emit(
                &mut on_progress,
                ScanJobStatus::Paused,
                None,
                Some(total_files),
            );
        }) {
            return acc.finish_cancelled(config, targets, started_at, yara.is_some());
        }

        let path_str = path.to_string_lossy().into_owned();
        let Ok(identity) = inspect_file_identity(&path) else {
            acc.error_files += 1;
            acc.push_issue(
                ScanIssueKind::Error,
                Some(path_str),
                "Unable to read file metadata or safe identity.",
            );
            continue;
        };

        let Ok((sha256, file_size)) = hash_bounded_file(&path, &identity) else {
            acc.skipped_files += 1;
            acc.push_issue(
                ScanIssueKind::Skipped,
                Some(path_str),
                "File skipped due to I/O, lock, or size limit.",
            );
            continue;
        };

        if is_sha256_excluded(&sha256, &exclusions) {
            continue;
        }

        if use_cache
            && matches!(
                storage.lookup_smart_cache(
                    &format!("{}:{}", identity.volume_serial, identity.file_index),
                    file_size,
                    identity.modified_unix_seconds,
                    &sha256,
                    &config.generation_key,
                ),
                Ok(Some(ScanVerdict::Clean))
            )
        {
            acc.scanned_files += 1;
            acc.cached_files += 1;
            acc.emit(
                &mut on_progress,
                ScanJobStatus::Running,
                Some(path_str),
                Some(total_files),
            );
            continue;
        }

        scan_queue.push(CandidateFile {
            path,
            path_str,
            identity,
            sha256,
        });
    }

    let yara_outcome = run_yara_phase(
        yara,
        &scan_queue,
        &mut acc,
        &mut yara_detected_paths,
        paused,
        cancelled,
        config.pause_poll_interval,
        total_files,
        &mut on_progress,
    );

    if cancelled.load(Ordering::Relaxed) {
        return acc.finish_cancelled(config, targets, started_at, yara.is_some());
    }

    let (clamav_outcome, engine_version, sig_version, sig_built_at) = run_clamav_phase(
        clamav,
        &scan_queue,
        config,
        &mut acc,
        cancelled,
        total_files,
        &mut on_progress,
    );

    let ended_status = if cancelled.load(Ordering::Relaxed) {
        ScanJobStatus::Cancelled
    } else if acc.skipped_files > 0
        || acc.error_files > 0
        || clamav_outcome == EngineOutcome::Unavailable
    {
        if scan_queue.is_empty()
            && acc.cached_files > 0
            && acc.error_files == 0
            && acc.skipped_files == 0
        {
            ScanJobStatus::Completed
        } else {
            ScanJobStatus::Partial
        }
    } else {
        ScanJobStatus::Completed
    };

    let report = acc.into_report(
        ended_status,
        clamav_outcome,
        yara_outcome,
        engine_version,
        sig_version,
        sig_built_at,
        config.yara_generation.clone(),
        targets,
        started_at,
    );

    if report.verdict == ScanVerdict::Clean && ended_status == ScanJobStatus::Completed {
        cache_verified_clean_files(storage, &scan_queue, &config.generation_key);
    }

    report
}

struct ScanAccumulator {
    job_id: String,
    mode: ScanMode,
    scanned_files: u64,
    skipped_files: u64,
    detected_files: u64,
    error_files: u64,
    cached_files: u64,
    findings: Vec<ScanFinding>,
    issues: Vec<ScanIssue>,
    detected_path_set: HashSet<String>,
}

impl ScanAccumulator {
    fn new(job_id: &str, mode: ScanMode) -> Self {
        Self {
            job_id: job_id.to_owned(),
            mode,
            scanned_files: 0,
            skipped_files: 0,
            detected_files: 0,
            error_files: 0,
            cached_files: 0,
            findings: Vec::new(),
            issues: Vec::new(),
            detected_path_set: HashSet::new(),
        }
    }

    fn push_finding(&mut self, finding: ScanFinding) {
        if self
            .detected_path_set
            .insert(finding.path.to_ascii_lowercase())
        {
            self.detected_files += 1;
        }
        if self.findings.len() < MAX_FINDINGS_CAP {
            self.findings.push(finding);
        }
    }

    fn push_issue(&mut self, kind: ScanIssueKind, path: Option<String>, reason: &str) {
        if self.issues.len() < MAX_ISSUES_CAP {
            self.issues.push(ScanIssue {
                kind,
                path,
                reason: reason.to_owned(),
            });
        }
    }

    fn emit(
        &self,
        cb: &mut impl FnMut(ScanProgress),
        status: ScanJobStatus,
        current_path: Option<String>,
        total_files: Option<u64>,
    ) {
        cb(ScanProgress {
            job_id: self.job_id.clone(),
            status,
            mode: self.mode,
            current_path,
            scanned_files: self.scanned_files,
            skipped_files: self.skipped_files,
            detected_files: self.detected_files,
            error_files: self.error_files,
            cached_files: self.cached_files,
            total_files,
        });
    }

    fn finish_cancelled(
        self,
        config: &PipelineConfig,
        targets: Vec<String>,
        started_at: u64,
        yara_present: bool,
    ) -> ScanReport {
        let yara = if yara_present {
            EngineOutcome::Partial
        } else {
            EngineOutcome::Unavailable
        };
        self.into_report(
            ScanJobStatus::Cancelled,
            EngineOutcome::Unavailable,
            yara,
            None,
            None,
            None,
            config.yara_generation.clone(),
            targets,
            started_at,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn into_report(
        self,
        status: ScanJobStatus,
        clamav: EngineOutcome,
        yara_x: EngineOutcome,
        engine_version: Option<String>,
        signature_version: Option<u32>,
        signature_built_at_unix_seconds: Option<u64>,
        yara_generation: Option<String>,
        targets: Vec<String>,
        started_at: u64,
    ) -> ScanReport {
        let verdict = if self.detected_files > 0 {
            ScanVerdict::Detected
        } else if status == ScanJobStatus::Completed
            && clamav == EngineOutcome::Clean
            && yara_x == EngineOutcome::Clean
            && self.skipped_files == 0
            && self.error_files == 0
        {
            ScanVerdict::Clean
        } else {
            ScanVerdict::Unknown
        };

        ScanReport {
            job_id: self.job_id,
            mode: self.mode,
            status,
            verdict,
            clamav,
            yara_x,
            engine_version,
            signature_version,
            signature_built_at_unix_seconds,
            yara_generation,
            targets,
            scanned_files: self.scanned_files,
            skipped_files: self.skipped_files,
            detected_files: self.detected_files,
            error_files: self.error_files,
            cached_files: self.cached_files,
            started_at_unix_seconds: started_at,
            ended_at_unix_seconds: now_unix_seconds(),
            findings: self.findings,
            issues: self.issues,
        }
    }
}

fn collect_candidate_paths(
    targets: &[String],
    config: &PipelineConfig,
    exclusions: &[ExclusionEntry],
    acc: &mut ScanAccumulator,
    paused: &AtomicBool,
    cancelled: &AtomicBool,
    on_progress: &mut impl FnMut(ScanProgress),
) -> Vec<PathBuf> {
    let mut stack = Vec::new();
    let mut out = Vec::new();
    let mut visited_dirs = HashSet::new();
    let defs_dir = config.data_dir.join("definitions");

    for raw in targets {
        stack.push(PathBuf::from(raw));
    }

    while let Some(path) = stack.pop() {
        if wait_if_paused_or_cancelled(paused, cancelled, config.pause_poll_interval, || {
            acc.emit(on_progress, ScanJobStatus::Paused, None, None);
        }) {
            break;
        }

        if path.starts_with(&config.vault_dir) || path.starts_with(&defs_dir) {
            continue;
        }
        if is_path_excluded(&path, exclusions) {
            continue;
        }
        if is_reparse_point(&path) {
            acc.skipped_files += 1;
            acc.push_issue(
                ScanIssueKind::Skipped,
                Some(path.to_string_lossy().into_owned()),
                "Skipped reparse point / symbolic link.",
            );
            continue;
        }
        if !path.is_absolute() || !path.exists() {
            acc.error_files += 1;
            acc.push_issue(
                ScanIssueKind::Error,
                Some(path.to_string_lossy().into_owned()),
                "Target path does not exist or is not absolute.",
            );
            continue;
        }

        if path.is_file() {
            out.push(path);
        } else if path.is_dir() {
            let key = path.to_string_lossy().to_ascii_lowercase();
            if !visited_dirs.insert(key) {
                continue;
            }
            match fs::read_dir(&path) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        stack.push(entry.path());
                    }
                }
                Err(err) => {
                    acc.error_files += 1;
                    acc.push_issue(
                        ScanIssueKind::Error,
                        Some(path.to_string_lossy().into_owned()),
                        &format!("Cannot read directory: {err}"),
                    );
                }
            }
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn run_yara_phase(
    yara: Option<&YaraScanner>,
    queue: &[CandidateFile],
    acc: &mut ScanAccumulator,
    yara_detected_paths: &mut HashSet<String>,
    paused: &AtomicBool,
    cancelled: &AtomicBool,
    poll: Duration,
    total_files: u64,
    on_progress: &mut impl FnMut(ScanProgress),
) -> EngineOutcome {
    if queue.is_empty() {
        return if yara.is_some() {
            EngineOutcome::Clean
        } else {
            EngineOutcome::Unavailable
        };
    }
    let Some(scanner) = yara else {
        acc.error_files += 1;
        acc.push_issue(
            ScanIssueKind::Error,
            None,
            "Active YARA-X ruleset is not loaded.",
        );
        return EngineOutcome::Unavailable;
    };

    let mut had_detection = false;
    let mut had_error = false;

    for candidate in queue {
        if wait_if_paused_or_cancelled(paused, cancelled, poll, || {
            acc.emit(on_progress, ScanJobStatus::Paused, None, Some(total_files));
        }) {
            return if had_detection {
                EngineOutcome::Detected
            } else {
                EngineOutcome::Partial
            };
        }

        match fs::read(&candidate.path) {
            Ok(bytes) => match scanner.scan_bytes(&bytes) {
                Ok(rules) => {
                    acc.scanned_files += 1;
                    if !rules.is_empty() {
                        had_detection = true;
                        yara_detected_paths.insert(candidate.path_str.to_ascii_lowercase());
                        for rule in rules {
                            acc.push_finding(ScanFinding {
                                engine: ScanEngine::YaraX,
                                path: candidate.path_str.clone(),
                                signature: rule,
                                sha256: Some(candidate.sha256.clone()),
                            });
                        }
                    }
                }
                Err(err) => {
                    had_error = true;
                    acc.error_files += 1;
                    acc.push_issue(
                        ScanIssueKind::Error,
                        Some(candidate.path_str.clone()),
                        &format!("YARA-X scan failed: {err}"),
                    );
                }
            },
            Err(err) => {
                had_error = true;
                acc.error_files += 1;
                acc.push_issue(
                    ScanIssueKind::Error,
                    Some(candidate.path_str.clone()),
                    &format!("Read failed before YARA-X scan: {err}"),
                );
            }
        }

        acc.emit(
            on_progress,
            ScanJobStatus::Running,
            Some(candidate.path_str.clone()),
            Some(total_files),
        );
    }

    if had_detection {
        EngineOutcome::Detected
    } else if had_error {
        EngineOutcome::Error
    } else {
        EngineOutcome::Clean
    }
}

fn run_clamav_phase(
    clamav: Option<&ClamAvScanner>,
    queue: &[CandidateFile],
    config: &PipelineConfig,
    acc: &mut ScanAccumulator,
    cancelled: &AtomicBool,
    total_files: u64,
    on_progress: &mut impl FnMut(ScanProgress),
) -> (EngineOutcome, Option<String>, Option<u32>, Option<u64>) {
    let Some(scanner) = clamav else {
        if queue.is_empty() {
            return (EngineOutcome::Clean, None, None, None);
        }
        acc.push_issue(
            ScanIssueKind::Error,
            None,
            "ClamAV engine or signature database is not available on this host.",
        );
        return (EngineOutcome::Unavailable, None, None, None);
    };

    if queue.is_empty() {
        if let Ok((ver, fresh)) = scanner.probe() {
            let built_at = ver
                .database_built_at
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let outcome = if fresh {
                EngineOutcome::Clean
            } else {
                EngineOutcome::Stale
            };
            return (
                outcome,
                Some(ver.engine_version),
                Some(ver.database_version),
                Some(built_at),
            );
        }
        return (EngineOutcome::Unavailable, None, None, None);
    }

    let (list_path, sha_map) = match write_clamav_file_list(&config.data_dir, queue) {
        Ok(pair) => pair,
        Err(reason) => {
            acc.error_files += 1;
            acc.push_issue(ScanIssueKind::Error, None, &reason);
            return (EngineOutcome::Error, None, None, None);
        }
    };

    let base_scanned = acc.cached_files;
    let res = scanner.scan_file_list(&list_path, cancelled, |prog| {
        on_progress(ScanProgress {
            job_id: acc.job_id.clone(),
            status: ScanJobStatus::Running,
            mode: acc.mode,
            current_path: prog.current_path,
            scanned_files: base_scanned.max(prog.scanned_files),
            skipped_files: acc.skipped_files + prog.skipped_files,
            detected_files: acc.detected_files.max(prog.detected_files),
            error_files: acc.error_files + prog.error_files,
            cached_files: acc.cached_files,
            total_files: Some(total_files),
        });
    });
    let _ = fs::remove_file(&list_path);

    match res {
        Ok(summary) => {
            let built_at = summary
                .database_built_at
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            acc.scanned_files = acc.scanned_files.max(base_scanned + summary.scanned_files);
            acc.skipped_files += summary.skipped_files;
            acc.error_files += summary.error_files;
            for finding in summary.findings {
                let sha = sha_map.get(&finding.path.to_ascii_lowercase()).cloned();
                acc.push_finding(ScanFinding {
                    engine: ScanEngine::ClamAv,
                    path: finding.path,
                    signature: finding.signature,
                    sha256: sha,
                });
            }
            for issue in summary.issues {
                acc.push_issue(issue.kind, issue.path, &issue.reason);
            }
            let final_outcome = if summary.termination == ScanTermination::Completed {
                summary.outcome
            } else {
                EngineOutcome::Partial
            };
            (
                final_outcome,
                Some(summary.engine_version),
                Some(summary.database_version),
                Some(built_at),
            )
        }
        Err(err) => {
            acc.error_files += 1;
            acc.push_issue(
                ScanIssueKind::Error,
                None,
                &format!("ClamAV scan execution error: {err}"),
            );
            (EngineOutcome::Error, None, None, None)
        }
    }
}

fn write_clamav_file_list(
    data_dir: &Path,
    queue: &[CandidateFile],
) -> Result<(PathBuf, HashMap<String, String>), String> {
    let list_dir = data_dir.join("tmp");
    fs::create_dir_all(&list_dir)
        .map_err(|err| format!("Unable to create temporary ClamAV list directory: {err}"))?;
    let list_path = list_dir.join(format!("clamav-list-{}.txt", Uuid::new_v4()));
    let mut sha_map = HashMap::with_capacity(queue.len());
    let mut file = File::create(&list_path)
        .map_err(|err| format!("Unable to create ClamAV target list: {err}"))?;
    for item in queue {
        sha_map.insert(item.path_str.to_ascii_lowercase(), item.sha256.clone());
        if writeln!(file, "{}", item.path_str).is_err() {
            let _ = fs::remove_file(&list_path);
            return Err("Failed writing ClamAV target list.".to_owned());
        }
    }
    Ok((list_path, sha_map))
}

fn cache_verified_clean_files(storage: &Storage, files: &[CandidateFile], generation_key: &str) {
    for item in files {
        let _ = storage.upsert_smart_cache(&SmartCacheRecord {
            file_identity: format!(
                "{}:{}",
                item.identity.volume_serial, item.identity.file_index
            ),
            volume_serial: item.identity.volume_serial,
            file_index: item.identity.file_index,
            size_bytes: item.identity.size_bytes,
            modified_unix_seconds: item.identity.modified_unix_seconds,
            sha256: item.sha256.clone(),
            generation_key: generation_key.to_owned(),
            verdict: ScanVerdict::Clean,
        });
    }
}

fn hash_bounded_file(path: &Path, identity: &FileIdentity) -> Result<(String, u64), String> {
    if identity.size_bytes > MAX_YARA_FILE_BYTES {
        return Err("File exceeds bounded scan cap".to_owned());
    }
    if identity.size_bytes == 0 {
        return Ok((sha256_bytes_hex(&[]), 0));
    }
    sha256_file_hex(path).map_err(|e| e.to_string())
}

fn is_path_excluded(path: &Path, exclusions: &[ExclusionEntry]) -> bool {
    let norm = path.to_string_lossy().to_ascii_lowercase();
    for ex in exclusions {
        let val = ex.value.trim().to_ascii_lowercase();
        if val.is_empty() {
            continue;
        }
        match ex.kind {
            ExclusionKind::Path if norm == val => return true,
            ExclusionKind::FolderTree
                if norm == val
                    || norm.starts_with(&format!("{val}\\"))
                    || norm.starts_with(&format!("{val}/")) =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
}

fn is_sha256_excluded(sha256: &str, exclusions: &[ExclusionEntry]) -> bool {
    exclusions
        .iter()
        .any(|ex| ex.kind == ExclusionKind::Sha256 && ex.value.trim().eq_ignore_ascii_case(sha256))
}

fn wait_if_paused_or_cancelled(
    paused: &AtomicBool,
    cancelled: &AtomicBool,
    poll: Duration,
    mut on_paused: impl FnMut(),
) -> bool {
    if cancelled.load(Ordering::Relaxed) {
        return true;
    }
    if paused.load(Ordering::Relaxed) {
        on_paused();
    }
    while paused.load(Ordering::Relaxed) {
        if cancelled.load(Ordering::Relaxed) {
            return true;
        }
        thread::sleep(poll);
    }
    cancelled.load(Ordering::Relaxed)
}

fn now_unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
