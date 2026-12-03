use std::{
    collections::{HashMap, HashSet},
    env,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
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
    sha256: Option<String>,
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

    let mut acc = ScanAccumulator::new(job_id, request.mode, started_at, targets.clone());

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
        );
    }

    acc.emit(
        &mut on_progress,
        ScanJobStatus::Preparing,
        Some("Discovering files..."),
        None,
        None,
        None,
    );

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
    acc.files_discovered = total_files;

    if cancelled.load(Ordering::Relaxed) {
        return acc.finish_cancelled(config, yara.is_some());
    }

    let mut scan_queue = Vec::with_capacity(discovered.len());
    let mut sha_map: HashMap<String, String> = HashMap::new();
    let mut yara_detected_paths = HashSet::new();
    let mut last_prep_emit = Instant::now();

    for (idx, path) in discovered.into_iter().enumerate() {
        if wait_if_paused_or_cancelled(paused, cancelled, config.pause_poll_interval, || {
            acc.emit(
                &mut on_progress,
                ScanJobStatus::Paused,
                Some("Paused"),
                None,
                Some(total_files),
                None,
            );
        }) {
            return acc.finish_cancelled(config, yara.is_some());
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

        if identity.size_bytes > MAX_YARA_FILE_BYTES {
            acc.skipped_files += 1;
            acc.push_issue(
                ScanIssueKind::Skipped,
                Some(path_str),
                "File skipped because it exceeds the 64 MiB scan limit.",
            );
            continue;
        }

        let mut cached_sha = None;
        if use_cache {
            let Ok((sha256, file_size)) = hash_bounded_file(&path, &identity) else {
                acc.skipped_files += 1;
                acc.push_issue(
                    ScanIssueKind::Skipped,
                    Some(path_str),
                    "File skipped due to I/O or file lock.",
                );
                continue;
            };
            if is_sha256_excluded(&sha256, &exclusions) {
                continue;
            }
            if matches!(
                storage.lookup_smart_cache(
                    &format!("{}:{}", identity.volume_serial, identity.file_index),
                    file_size,
                    identity.modified_unix_seconds,
                    &sha256,
                    &config.generation_key,
                ),
                Ok(Some(ScanVerdict::Clean))
            ) {
                acc.scanned_files += 1;
                acc.cached_files += 1;
                acc.emit(
                    &mut on_progress,
                    ScanJobStatus::Running,
                    Some("Checking files via smart scan cache"),
                    Some(path_str),
                    Some(total_files),
                    Some("Smart cache"),
                );
                continue;
            }
            sha_map.insert(path_str.to_ascii_lowercase(), sha256.clone());
            cached_sha = Some(sha256);

            if idx % 20 == 0 || last_prep_emit.elapsed() >= Duration::from_millis(120) {
                last_prep_emit = Instant::now();
                acc.emit(
                    &mut on_progress,
                    ScanJobStatus::Preparing,
                    Some("Checking smart scan cache..."),
                    Some(path_str.clone()),
                    Some(total_files),
                    Some("Smart cache"),
                );
            }
        }

        scan_queue.push(CandidateFile {
            path,
            path_str,
            identity,
            sha256: cached_sha,
        });
    }

    acc.emit(
        &mut on_progress,
        ScanJobStatus::Running,
        Some("Scanning files..."),
        scan_queue.first().map(|c| c.path_str.clone()),
        Some(total_files),
        Some(if clamav.is_some() && yara.is_some() {
            "YARA-X + ClamAV"
        } else if yara.is_some() {
            "YARA-X"
        } else {
            "ClamAV"
        }),
    );

    let yara_outcome = run_yara_phase(
        yara,
        &scan_queue,
        &exclusions,
        &mut sha_map,
        &mut acc,
        &mut yara_detected_paths,
        paused,
        cancelled,
        config.pause_poll_interval,
        total_files,
        &mut on_progress,
    );

    if cancelled.load(Ordering::Relaxed) {
        return acc.finish_cancelled(config, yara.is_some());
    }

    let (clamav_outcome, engine_version, sig_version, sig_built_at) = run_clamav_phase(
        clamav,
        &scan_queue,
        &exclusions,
        &mut sha_map,
        config,
        &mut acc,
        paused,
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
    );

    if report.verdict == ScanVerdict::Clean && ended_status == ScanJobStatus::Completed {
        cache_verified_clean_files(storage, &scan_queue, &sha_map, &config.generation_key);
    }

    report
}

struct ScanAccumulator {
    job_id: String,
    mode: ScanMode,
    started_at: u64,
    targets: Vec<String>,
    files_discovered: u64,
    scanned_files: u64,
    files_analyzed: u64,
    skipped_files: u64,
    detected_files: u64,
    error_files: u64,
    cached_files: u64,
    findings: Vec<ScanFinding>,
    issues: Vec<ScanIssue>,
    detected_path_set: HashSet<String>,
}

impl ScanAccumulator {
    fn new(job_id: &str, mode: ScanMode, started_at: u64, targets: Vec<String>) -> Self {
        Self {
            job_id: job_id.to_owned(),
            mode,
            started_at,
            targets,
            files_discovered: 0,
            scanned_files: 0,
            files_analyzed: 0,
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
        status_detail: Option<&str>,
        current_path: Option<String>,
        total_files: Option<u64>,
        engine_label: Option<&str>,
    ) {
        cb(ScanProgress {
            job_id: self.job_id.clone(),
            status,
            status_detail: status_detail.map(str::to_owned),
            mode: self.mode,
            current_path,
            scanned_files: self.scanned_files,
            files_discovered: self.files_discovered,
            files_analyzed: self.files_analyzed,
            skipped_files: self.skipped_files,
            detected_files: self.detected_files,
            quarantined_files: 0,
            failed_quarantines: 0,
            error_files: self.error_files,
            cached_files: self.cached_files,
            total_files,
            started_at_unix_seconds: self.started_at,
            targets: self.targets.clone(),
            engine_label: engine_label.map(str::to_owned),
        });
    }

    fn finish_cancelled(self, config: &PipelineConfig, yara_present: bool) -> ScanReport {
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
            targets: self.targets,
            scanned_files: self.scanned_files,
            files_analyzed: self.files_analyzed,
            skipped_files: self.skipped_files,
            detected_files: self.detected_files,
            quarantined_files: 0,
            failed_quarantines: 0,
            error_files: self.error_files,
            cached_files: self.cached_files,
            started_at_unix_seconds: self.started_at,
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
    let mut last_emit = Instant::now();

    for raw in targets {
        stack.push(PathBuf::from(raw));
    }

    while let Some(path) = stack.pop() {
        if wait_if_paused_or_cancelled(paused, cancelled, config.pause_poll_interval, || {
            acc.emit(
                on_progress,
                ScanJobStatus::Paused,
                Some("Paused"),
                None,
                None,
                None,
            );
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
            let current_display = path.to_string_lossy().into_owned();
            out.push(path);
            acc.files_discovered = out.len() as u64;
            if out.len() == 1
                || out.len().is_multiple_of(25)
                || last_emit.elapsed() >= Duration::from_millis(120)
            {
                last_emit = Instant::now();
                acc.emit(
                    on_progress,
                    ScanJobStatus::Preparing,
                    Some("Discovering files..."),
                    Some(current_display),
                    None,
                    None,
                );
            }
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
    acc.files_discovered = out.len() as u64;
    if !out.is_empty() {
        acc.emit(
            on_progress,
            ScanJobStatus::Preparing,
            Some("Discovery complete"),
            out.last().map(|p| p.to_string_lossy().into_owned()),
            None,
            None,
        );
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn run_yara_phase(
    yara: Option<&YaraScanner>,
    queue: &[CandidateFile],
    exclusions: &[ExclusionEntry],
    sha_map: &mut HashMap<String, String>,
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

    let mut state = YaraBatchState::default();
    let mut last_emit = Instant::now();

    for (idx, candidate) in queue.iter().enumerate() {
        if wait_if_paused_or_cancelled(paused, cancelled, poll, || {
            acc.emit(
                on_progress,
                ScanJobStatus::Paused,
                Some("Paused"),
                None,
                Some(total_files),
                Some("YARA-X"),
            );
        }) {
            return if state.had_detection {
                EngineOutcome::Detected
            } else {
                EngineOutcome::Partial
            };
        }

        scan_single_yara_candidate(
            scanner,
            candidate,
            exclusions,
            sha_map,
            acc,
            yara_detected_paths,
            &mut state,
        );

        if total_files <= 100
            || idx == 0
            || idx.saturating_add(1) == queue.len()
            || idx.is_multiple_of(8)
            || last_emit.elapsed() >= Duration::from_millis(80)
        {
            last_emit = Instant::now();
            acc.emit(
                on_progress,
                ScanJobStatus::Running,
                Some("Scanning with YARA-X rules"),
                Some(candidate.path_str.clone()),
                Some(total_files),
                Some("YARA-X"),
            );
        }
    }

    if state.had_detection {
        EngineOutcome::Detected
    } else if state.had_error {
        EngineOutcome::Error
    } else {
        EngineOutcome::Clean
    }
}

#[derive(Default)]
struct YaraBatchState {
    had_detection: bool,
    had_error: bool,
}

fn scan_single_yara_candidate(
    scanner: &YaraScanner,
    candidate: &CandidateFile,
    exclusions: &[ExclusionEntry],
    sha_map: &mut HashMap<String, String>,
    acc: &mut ScanAccumulator,
    yara_detected_paths: &mut HashSet<String>,
    state: &mut YaraBatchState,
) {
    match fs::read(&candidate.path) {
        Ok(bytes) => {
            let sha = candidate
                .sha256
                .clone()
                .unwrap_or_else(|| sha256_bytes_hex(&bytes));
            sha_map.insert(candidate.path_str.to_ascii_lowercase(), sha.clone());
            if is_sha256_excluded(&sha, exclusions) {
                acc.scanned_files += 1;
                acc.skipped_files += 1;
                return;
            }
            match scanner.scan_bytes(&bytes) {
                Ok(rules) => {
                    acc.scanned_files += 1;
                    acc.files_analyzed += 1;
                    if !rules.is_empty() {
                        state.had_detection = true;
                        yara_detected_paths.insert(candidate.path_str.to_ascii_lowercase());
                        for rule in rules {
                            acc.push_finding(ScanFinding {
                                engine: ScanEngine::YaraX,
                                path: candidate.path_str.clone(),
                                signature: rule,
                                sha256: Some(sha.clone()),
                            });
                        }
                    }
                }
                Err(err) => {
                    state.had_error = true;
                    acc.error_files += 1;
                    acc.push_issue(
                        ScanIssueKind::Error,
                        Some(candidate.path_str.clone()),
                        &format!("YARA-X scan failed: {err}"),
                    );
                }
            }
        }
        Err(err) => {
            state.had_error = true;
            acc.error_files += 1;
            acc.push_issue(
                ScanIssueKind::Error,
                Some(candidate.path_str.clone()),
                &format!("Read failed before YARA-X scan: {err}"),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn run_clamav_phase(
    clamav: Option<&ClamAvScanner>,
    queue: &[CandidateFile],
    exclusions: &[ExclusionEntry],
    sha_map: &mut HashMap<String, String>,
    config: &PipelineConfig,
    acc: &mut ScanAccumulator,
    paused: &AtomicBool,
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

    acc.emit(
        on_progress,
        ScanJobStatus::Running,
        Some("Loading ClamAV signature database & scanning..."),
        queue.first().map(|c| c.path_str.clone()),
        Some(total_files),
        Some("ClamAV"),
    );

    let mut state = ClamAvBatchState::default();
    for chunk in queue.chunks(500) {
        if wait_if_paused_or_cancelled(paused, cancelled, config.pause_poll_interval, || {
            acc.emit(
                on_progress,
                ScanJobStatus::Paused,
                Some("Paused"),
                None,
                Some(total_files),
                Some("ClamAV"),
            );
        }) {
            let outcome = if state.had_detection {
                EngineOutcome::Detected
            } else {
                EngineOutcome::Partial
            };
            return (
                outcome,
                state.engine_version,
                state.signature_version,
                state.built_at,
            );
        }
        if !execute_clamav_chunk(
            scanner,
            chunk,
            exclusions,
            sha_map,
            config,
            acc,
            cancelled,
            total_files,
            on_progress,
            &mut state,
        ) {
            break;
        }
    }

    let final_outcome = if state.had_detection {
        EngineOutcome::Detected
    } else if state.had_error {
        EngineOutcome::Error
    } else if !state.all_fresh {
        EngineOutcome::Stale
    } else {
        EngineOutcome::Clean
    };
    (
        final_outcome,
        state.engine_version,
        state.signature_version,
        state.built_at,
    )
}

struct ClamAvBatchState {
    engine_version: Option<String>,
    signature_version: Option<u32>,
    built_at: Option<u64>,
    had_detection: bool,
    had_error: bool,
    all_fresh: bool,
    chunk_offset: u64,
}

impl Default for ClamAvBatchState {
    fn default() -> Self {
        Self {
            engine_version: None,
            signature_version: None,
            built_at: None,
            had_detection: false,
            had_error: false,
            all_fresh: true,
            chunk_offset: 0,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_clamav_chunk(
    scanner: &ClamAvScanner,
    chunk: &[CandidateFile],
    exclusions: &[ExclusionEntry],
    sha_map: &mut HashMap<String, String>,
    config: &PipelineConfig,
    acc: &mut ScanAccumulator,
    cancelled: &AtomicBool,
    total_files: u64,
    on_progress: &mut impl FnMut(ScanProgress),
    state: &mut ClamAvBatchState,
) -> bool {
    let list_path = match write_clamav_file_list(&config.data_dir, chunk) {
        Ok(path) => path,
        Err(reason) => {
            acc.error_files += 1;
            acc.push_issue(ScanIssueKind::Error, None, &reason);
            state.had_error = true;
            return false;
        }
    };

    let base_scanned = acc.cached_files;
    let files_discovered = acc.files_discovered;
    let files_analyzed_so_far = acc.files_analyzed;
    let started_at = acc.started_at;
    let targets = acc.targets.clone();
    let chunk_offset = state.chunk_offset;

    let res = scanner.scan_file_list(&list_path, cancelled, |prog| {
        let clam_checked = chunk_offset + prog.scanned_files;
        let scanned_now = (base_scanned + clam_checked)
            .max(acc.scanned_files)
            .min(total_files);
        on_progress(ScanProgress {
            job_id: acc.job_id.clone(),
            status: ScanJobStatus::Running,
            status_detail: Some("Scanning with ClamAV signatures".to_owned()),
            mode: acc.mode,
            current_path: prog.current_path,
            scanned_files: scanned_now,
            files_discovered,
            files_analyzed: files_analyzed_so_far.max(clam_checked).min(total_files),
            skipped_files: acc.skipped_files + prog.skipped_files,
            detected_files: acc.detected_files.max(prog.detected_files),
            quarantined_files: 0,
            failed_quarantines: 0,
            error_files: acc.error_files + prog.error_files,
            cached_files: acc.cached_files,
            total_files: Some(total_files),
            started_at_unix_seconds: started_at,
            targets: targets.clone(),
            engine_label: Some("ClamAV".to_owned()),
        });
    });
    let _ = fs::remove_file(&list_path);

    match res {
        Ok(summary) => record_clamav_chunk_outcome(
            summary,
            exclusions,
            sha_map,
            acc,
            state,
            base_scanned,
            total_files,
        ),
        Err(err) => {
            acc.error_files += 1;
            acc.push_issue(
                ScanIssueKind::Error,
                None,
                &format!("ClamAV scan execution error: {err}"),
            );
            state.had_error = true;
            false
        }
    }
}

fn record_clamav_chunk_outcome(
    summary: crate::clamav::ClamAvScanSummary,
    exclusions: &[ExclusionEntry],
    sha_map: &mut HashMap<String, String>,
    acc: &mut ScanAccumulator,
    state: &mut ClamAvBatchState,
    base_scanned: u64,
    total_files: u64,
) -> bool {
    let built_at = summary
        .database_built_at
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    state.engine_version = Some(summary.engine_version);
    state.signature_version = Some(summary.database_version);
    state.built_at = Some(built_at);
    state.chunk_offset += summary.scanned_files;
    acc.scanned_files = acc
        .scanned_files
        .max((base_scanned + state.chunk_offset).min(total_files));
    acc.files_analyzed = acc.files_analyzed.max(state.chunk_offset.min(total_files));
    acc.skipped_files += summary.skipped_files;
    acc.error_files += summary.error_files;
    match summary.outcome {
        EngineOutcome::Detected => state.had_detection = true,
        EngineOutcome::Stale => state.all_fresh = false,
        EngineOutcome::Error | EngineOutcome::Unavailable => state.had_error = true,
        _ => {}
    }
    for finding in summary.findings {
        let key = finding.path.to_ascii_lowercase();
        let sha = sha_map.get(&key).cloned().or_else(|| {
            let computed = sha256_file_hex(Path::new(&finding.path))
                .ok()
                .map(|(h, _)| h);
            if let Some(ref h) = computed {
                sha_map.insert(key, h.clone());
            }
            computed
        });
        if sha
            .as_deref()
            .is_some_and(|h| is_sha256_excluded(h, exclusions))
        {
            continue;
        }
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
    summary.termination == ScanTermination::Completed
}

fn write_clamav_file_list(data_dir: &Path, queue: &[CandidateFile]) -> Result<PathBuf, String> {
    let list_dir = data_dir.join("tmp");
    fs::create_dir_all(&list_dir)
        .map_err(|err| format!("Unable to create temporary ClamAV list directory: {err}"))?;
    let list_path = list_dir.join(format!("clamav-list-{}.txt", Uuid::new_v4()));
    let mut file = File::create(&list_path)
        .map_err(|err| format!("Unable to create ClamAV target list: {err}"))?;
    for item in queue {
        if writeln!(file, "{}", item.path_str).is_err() {
            let _ = fs::remove_file(&list_path);
            return Err("Failed writing ClamAV target list.".to_owned());
        }
    }
    Ok(list_path)
}

fn cache_verified_clean_files(
    storage: &Storage,
    files: &[CandidateFile],
    sha_map: &HashMap<String, String>,
    generation_key: &str,
) {
    for item in files {
        let Some(sha256) = item
            .sha256
            .clone()
            .or_else(|| sha_map.get(&item.path_str.to_ascii_lowercase()).cloned())
        else {
            continue;
        };
        let _ = storage.upsert_smart_cache(&SmartCacheRecord {
            file_identity: format!(
                "{}:{}",
                item.identity.volume_serial, item.identity.file_index
            ),
            volume_serial: item.identity.volume_serial,
            file_index: item.identity.file_index,
            size_bytes: item.identity.size_bytes,
            modified_unix_seconds: item.identity.modified_unix_seconds,
            sha256,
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
