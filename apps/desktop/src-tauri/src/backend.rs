use std::{
    collections::HashSet,
    env,
    ffi::OsString,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use shieldplus_contracts::{
    CapabilityState, CapabilityStatus,
    scan::{
        ApiError, ApiErrorCode, EngineOutcome, EngineStatus, EngineStatusState, RuntimeStatus,
        ScanEngine, ScanFinding, ScanHistoryPage, ScanIssue, ScanIssueKind, ScanJobStatus,
        ScanProgress, ScanReport, ScanVerdict, aggregate_verdict,
    },
};
use shieldplus_scanner::clamav::{ClamAvScanSummary, ClamAvScanner, ScanTermination};
use shieldplus_service::{ServiceReadiness, read_status};
use tauri::{State, ipc::Channel};
use uuid::Uuid;

use crate::scan_history::{ScanHistoryError, ScanHistoryStore};

pub struct AppState {
    scanner: Option<ClamAvScanner>,
    scanner_configuration_error: bool,
    active: Arc<Mutex<Option<ActiveScan>>>,
    history: Option<Arc<ScanHistoryStore>>,
}

struct ActiveScan {
    job_id: String,
    cancellation: Arc<AtomicBool>,
}

#[derive(Default)]
struct QuickScanPlan {
    targets: Vec<PathBuf>,
    issues: Vec<ScanIssue>,
}

impl AppState {
    pub fn new(database_path: Option<&std::path::Path>) -> Self {
        let history = database_path
            .as_ref()
            .and_then(|path| ScanHistoryStore::open(path).ok())
            .map(Arc::new);
        match ClamAvScanner::from_environment() {
            Ok(scanner) => Self {
                scanner,
                scanner_configuration_error: false,
                active: Arc::default(),
                history,
            },
            Err(_) => Self {
                scanner: None,
                scanner_configuration_error: true,
                active: Arc::default(),
                history,
            },
        }
    }

    fn history(&self) -> Result<Arc<ScanHistoryStore>, ApiError> {
        self.history.clone().ok_or_else(|| {
            api_error(
                ApiErrorCode::Internal,
                "Local scan history is unavailable. Check app-data folder access and retry.",
            )
        })
    }
}

#[tauri::command]
pub async fn get_runtime_status(state: State<'_, AppState>) -> Result<RuntimeStatus, ApiError> {
    let scanner = state.scanner.clone();
    let configuration_error = state.scanner_configuration_error;
    match tauri::async_runtime::spawn_blocking(move || {
        build_runtime_status(scanner.as_ref(), configuration_error)
    })
    .await
    {
        Ok(status) => Ok(status),
        Err(_) => Ok(build_runtime_status(None, true)),
    }
}

#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // Tauri extracts managed state from an owned State wrapper.
pub async fn get_last_scan(state: State<'_, AppState>) -> Result<Option<ScanReport>, ApiError> {
    let history = state.history()?;
    match tauri::async_runtime::spawn_blocking(move || history.latest()).await {
        Ok(Ok(report)) => Ok(report),
        Ok(Err(_)) | Err(_) => Err(api_error(
            ApiErrorCode::Internal,
            "Saved scan history could not be read.",
        )),
    }
}

#[tauri::command]
pub async fn get_scan_history(
    page: u32,
    state: State<'_, AppState>,
) -> Result<ScanHistoryPage, ApiError> {
    let history = state.history()?;
    match tauri::async_runtime::spawn_blocking(move || history.list_page(page)).await {
        Ok(Ok(history_page)) => Ok(history_page),
        Ok(Err(ScanHistoryError::PageOutOfRange)) => Err(api_error(
            ApiErrorCode::InvalidState,
            "The requested scan history page is out of range.",
        )),
        Ok(Err(_)) | Err(_) => Err(api_error(
            ApiErrorCode::Internal,
            "Local scan history could not be read.",
        )),
    }
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_scan_report(
    job_id: String,
    state: State<'_, AppState>,
) -> Result<Option<ScanReport>, ApiError> {
    let history = state.history()?;
    match tauri::async_runtime::spawn_blocking(move || history.by_id(&job_id)).await {
        Ok(Ok(report)) => Ok(report),
        Ok(Err(ScanHistoryError::ReportIdTooLong)) => Err(api_error(
            ApiErrorCode::InvalidState,
            "The requested scan report ID is invalid.",
        )),
        Ok(Err(_)) | Err(_) => Err(api_error(
            ApiErrorCode::Internal,
            "The saved scan report could not be read.",
        )),
    }
}

#[tauri::command(rename_all = "camelCase")]
pub async fn start_quick_scan(
    on_progress: Channel<ScanProgress>,
    state: State<'_, AppState>,
) -> Result<ScanReport, ApiError> {
    let scanner = state.scanner.clone().ok_or_else(|| {
        api_error(
            ApiErrorCode::EngineUnavailable,
            "ClamAV is not configured for this development build.",
        )
    })?;
    let active = Arc::clone(&state.active);
    let history = state.history()?;
    let job_id = format!("quick-{}", Uuid::new_v4());
    let cancellation = Arc::new(AtomicBool::new(false));
    let started_at_unix_seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| api_error(ApiErrorCode::Internal, "The system clock is unavailable."))?
        .as_secs();

    {
        let mut running = active
            .lock()
            .map_err(|_| api_error(ApiErrorCode::Internal, "Local scan state is unavailable."))?;
        if running.is_some() {
            return Err(api_error(ApiErrorCode::Busy, "A scan is already running."));
        }
        *running = Some(ActiveScan {
            job_id: job_id.clone(),
            cancellation: Arc::clone(&cancellation),
        });
    }

    if !send_scan_started(&on_progress, &job_id) {
        clear_active(&active, &job_id);
        return Err(api_error(
            ApiErrorCode::Internal,
            "Scan progress channel closed.",
        ));
    }

    let plan = quick_scan_targets();
    let report_targets = plan.targets.clone();
    let setup_issues = plan.issues;
    let summary = match execute_scan(
        scanner,
        plan.targets,
        Arc::clone(&cancellation),
        on_progress.clone(),
        job_id.clone(),
    )
    .await
    {
        Ok(summary) => summary,
        Err(error) => {
            clear_active(&active, &job_id);
            return Err(error);
        }
    };

    let report = build_scan_report(job_id.clone(), &report_targets, summary, setup_issues);
    let persist_result = tauri::async_runtime::spawn_blocking({
        let report = report.clone();
        move || history.save(&report, started_at_unix_seconds)
    })
    .await;
    if !matches!(persist_result, Ok(Ok(()))) {
        clear_active(&active, &job_id);
        return Err(api_error(
            ApiErrorCode::Internal,
            "Scan finished, but its result could not be saved locally.",
        ));
    }
    clear_active(&active, &job_id);
    let _ = on_progress.send(ScanProgress {
        job_id,
        status: report.status,
        current_path: None,
        scanned_files: report.scanned_files,
        skipped_files: report.skipped_files,
        detected_files: report.detected_files,
        error_files: report.error_files,
    });
    Ok(report)
}

#[tauri::command(rename_all = "camelCase")]
#[allow(clippy::needless_pass_by_value)] // Tauri deserializes command arguments and managed state by value.
pub fn cancel_scan(job_id: String, state: State<'_, AppState>) -> Result<(), ApiError> {
    let running = state
        .active
        .lock()
        .map_err(|_| api_error(ApiErrorCode::Internal, "Local scan state is unavailable."))?;
    match running.as_ref() {
        Some(scan) if scan.job_id == job_id => {
            scan.cancellation.store(true, Ordering::Relaxed);
            Ok(())
        }
        _ => Err(api_error(
            ApiErrorCode::ScanNotRunning,
            "That scan is no longer running.",
        )),
    }
}

fn send_scan_started(channel: &Channel<ScanProgress>, job_id: &str) -> bool {
    channel
        .send(ScanProgress {
            job_id: job_id.to_owned(),
            status: ScanJobStatus::Running,
            current_path: None,
            scanned_files: 0,
            skipped_files: 0,
            detected_files: 0,
            error_files: 0,
        })
        .is_ok()
}

async fn execute_scan(
    scanner: ClamAvScanner,
    targets: Vec<PathBuf>,
    cancellation: Arc<AtomicBool>,
    progress_channel: Channel<ScanProgress>,
    job_id: String,
) -> Result<ClamAvScanSummary, ApiError> {
    match tauri::async_runtime::spawn_blocking(move || {
        let mut last_progress_at = Instant::now();
        let mut last_detection_count = 0;
        scanner.scan_paths(&targets, &cancellation, |progress| {
            let detection_increased = progress.detected_files > last_detection_count;
            if !detection_increased && last_progress_at.elapsed() < Duration::from_millis(200) {
                return;
            }
            let _ = progress_channel.send(ScanProgress {
                job_id: job_id.clone(),
                status: ScanJobStatus::Running,
                current_path: progress.current_path,
                scanned_files: progress.scanned_files,
                skipped_files: progress.skipped_files,
                detected_files: progress.detected_files,
                error_files: progress.error_files,
            });
            last_progress_at = Instant::now();
            last_detection_count = progress.detected_files;
        })
    })
    .await
    {
        Ok(Ok(summary)) => Ok(summary),
        Ok(Err(_)) => Err(api_error(
            ApiErrorCode::EngineUnavailable,
            "ClamAV could not complete the scan. Check the engine and signature database.",
        )),
        Err(_) => Err(api_error(
            ApiErrorCode::Internal,
            "Scan worker stopped unexpectedly.",
        )),
    }
}

fn build_runtime_status(
    scanner: Option<&ClamAvScanner>,
    configuration_error: bool,
) -> RuntimeStatus {
    let clamav = match scanner {
        Some(scanner) => match scanner.probe() {
            Ok((version, fresh)) => EngineStatus {
                state: if fresh {
                    EngineStatusState::Available
                } else {
                    EngineStatusState::Stale
                },
                version: Some(version.engine_version),
                signature_version: Some(version.database_version),
                built_at_unix_seconds: version
                    .database_built_at
                    .duration_since(UNIX_EPOCH)
                    .ok()
                    .map(|age| age.as_secs()),
                reason: if fresh {
                    "ClamAV signature database is within the seven-day freshness window.".to_owned()
                } else {
                    "ClamAV signature database exceeds the seven-day freshness window.".to_owned()
                },
            },
            Err(_) => engine_status(EngineStatusState::Error, "ClamAV runtime probe failed."),
        },
        None if configuration_error => engine_status(
            EngineStatusState::Error,
            "ClamAV development configuration is invalid.",
        ),
        None => engine_status(
            EngineStatusState::Unavailable,
            "No packaged ClamAV engine is configured.",
        ),
    };

    RuntimeStatus {
        protection: CapabilityStatus {
            state: CapabilityState::Unknown,
            reason: "Complete protection requires verified YARA-X rules and background scanning.",
        },
        clamav,
        yara_x: engine_status(
            EngineStatusState::Unavailable,
            "No verified YARA-X rule generation is configured.",
        ),
        windows_service: service_status(read_status()),
    }
}

fn service_status(readiness: ServiceReadiness) -> EngineStatus {
    let (state, reason) = match readiness {
        ServiceReadiness::Running => (
            EngineStatusState::Available,
            "Windows reports that the service process is running. Background scanning is unavailable.",
        ),
        ServiceReadiness::Stopped => (
            EngineStatusState::Unavailable,
            "The Windows service is stopped.",
        ),
        ServiceReadiness::Pending => (
            EngineStatusState::Unavailable,
            "The Windows service is changing state.",
        ),
        ServiceReadiness::Paused => (
            EngineStatusState::Unavailable,
            "The Windows service is paused.",
        ),
        ServiceReadiness::NotInstalled => (
            EngineStatusState::Unavailable,
            "The Windows service is not installed.",
        ),
        ServiceReadiness::Unknown => (
            EngineStatusState::Error,
            "Windows service status could not be read.",
        ),
    };
    engine_status(state, reason)
}

fn engine_status(state: EngineStatusState, reason: &str) -> EngineStatus {
    EngineStatus {
        state,
        version: None,
        signature_version: None,
        built_at_unix_seconds: None,
        reason: reason.to_owned(),
    }
}

fn quick_scan_targets() -> QuickScanPlan {
    let mut plan = QuickScanPlan::default();
    let mut seen = HashSet::new();
    add_quick_target(
        env::var_os("USERPROFILE"),
        "USERPROFILE",
        "Downloads",
        &mut seen,
        &mut plan,
    );
    add_quick_target(
        env::var_os("USERPROFILE"),
        "USERPROFILE",
        "Desktop",
        &mut seen,
        &mut plan,
    );
    add_quick_target(env::var_os("TEMP"), "TEMP", ".", &mut seen, &mut plan);
    add_quick_target(
        env::var_os("APPDATA"),
        "APPDATA",
        "Microsoft/Windows/Start Menu/Programs/Startup",
        &mut seen,
        &mut plan,
    );
    add_quick_target(
        env::var_os("PROGRAMDATA"),
        "PROGRAMDATA",
        "Microsoft/Windows/Start Menu/Programs/StartUp",
        &mut seen,
        &mut plan,
    );
    plan
}

fn add_quick_target(
    root: Option<OsString>,
    environment_name: &str,
    relative_path: &str,
    seen: &mut HashSet<PathBuf>,
    plan: &mut QuickScanPlan,
) {
    let Some(root) = root.map(PathBuf::from) else {
        plan.issues.push(ScanIssue {
            kind: ScanIssueKind::Error,
            path: None,
            reason: format!("{environment_name} is unavailable; {relative_path} was not scanned."),
        });
        return;
    };
    if !root.is_absolute() {
        plan.issues.push(ScanIssue {
            kind: ScanIssueKind::Error,
            path: Some(root.to_string_lossy().into_owned()),
            reason: format!(
                "{environment_name} is not an absolute path; {relative_path} was not scanned."
            ),
        });
        return;
    }
    let target = if relative_path == "." {
        root
    } else {
        root.join(relative_path)
    };
    if seen.insert(target.clone()) {
        plan.targets.push(target);
    }
}

fn build_scan_report(
    job_id: String,
    targets: &[PathBuf],
    summary: ClamAvScanSummary,
    setup_issues: Vec<ScanIssue>,
) -> ScanReport {
    let yara_x = EngineOutcome::Unavailable;
    let setup_errors = setup_issues
        .iter()
        .filter(|issue| issue.kind == ScanIssueKind::Error)
        .count() as u64;
    let error_files = summary.error_files + setup_errors;
    let verdict = aggregate_verdict(summary.outcome, yara_x, summary.skipped_files, error_files);
    let status = match summary.termination {
        ScanTermination::Cancelled => ScanJobStatus::Cancelled,
        ScanTermination::TimedOut => ScanJobStatus::Failed,
        ScanTermination::Completed
            if summary.scanned_files == 0 && summary.outcome == EngineOutcome::Error =>
        {
            ScanJobStatus::Failed
        }
        ScanTermination::Completed
            if summary.skipped_files > 0
                || error_files > 0
                || verdict == ScanVerdict::Unknown
                || summary.outcome != EngineOutcome::Clean =>
        {
            ScanJobStatus::Partial
        }
        ScanTermination::Completed => ScanJobStatus::Completed,
    };
    ScanReport {
        job_id,
        status,
        verdict,
        clamav: summary.outcome,
        yara_x,
        engine_version: Some(summary.engine_version),
        signature_version: Some(summary.database_version),
        signature_built_at_unix_seconds: summary
            .database_built_at
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|age| age.as_secs()),
        targets: targets
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect(),
        scanned_files: summary.scanned_files,
        skipped_files: summary.skipped_files,
        detected_files: summary.detected_files,
        error_files,
        findings: summary
            .findings
            .into_iter()
            .map(|finding| ScanFinding {
                engine: ScanEngine::ClamAv,
                path: finding.path,
                signature: finding.signature,
            })
            .collect(),
        issues: summary.issues.into_iter().chain(setup_issues).collect(),
    }
}

fn clear_active(active: &Mutex<Option<ActiveScan>>, job_id: &str) {
    if let Ok(mut running) = active.lock()
        && running.as_ref().is_some_and(|scan| scan.job_id == job_id)
    {
        *running = None;
    }
}

fn api_error(code: ApiErrorCode, message: &str) -> ApiError {
    ApiError {
        code,
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::time::UNIX_EPOCH;

    use shieldplus_contracts::scan::{ScanIssue, ScanIssueKind, ScanJobStatus, ScanVerdict};
    use shieldplus_scanner::clamav::ClamAvFinding;

    use super::{
        AppState, ClamAvScanSummary, EngineOutcome, EngineStatusState, QuickScanPlan,
        ScanTermination, ServiceReadiness, add_quick_target, build_scan_report, service_status,
    };

    #[test]
    fn service_readiness_is_reported_separately_from_scan_coverage() {
        let running = service_status(ServiceReadiness::Running);
        assert_eq!(running.state, EngineStatusState::Available);
        assert!(
            running
                .reason
                .contains("Background scanning is unavailable")
        );
        assert_eq!(
            service_status(ServiceReadiness::NotInstalled).state,
            EngineStatusState::Unavailable
        );
        assert_eq!(
            service_status(ServiceReadiness::Unknown).state,
            EngineStatusState::Error
        );
    }

    #[test]
    fn missing_history_storage_is_reported_without_panicking() {
        let state = AppState::new(None);

        assert!(state.history().is_err());
    }

    #[test]
    fn missing_quick_scan_root_is_reported_instead_of_silently_omitted() {
        let mut plan = QuickScanPlan::default();
        let mut seen = HashSet::new();

        add_quick_target(None, "TEMP", "temporary directory", &mut seen, &mut plan);

        assert_eq!(plan.targets.first(), None);
        assert_eq!(plan.issues.len(), 1);
        assert_eq!(plan.issues[0].kind, ScanIssueKind::Error);
        assert!(plan.issues[0].reason.contains("TEMP"));
    }

    fn summary(outcome: EngineOutcome, termination: ScanTermination) -> ClamAvScanSummary {
        ClamAvScanSummary {
            outcome,
            termination,
            engine_version: "1.5.3".to_owned(),
            database_version: 28_096,
            database_built_at: UNIX_EPOCH,
            signature_fresh: false,
            scanned_files: 1,
            skipped_files: 0,
            detected_files: u64::from(outcome == EngineOutcome::Detected),
            error_files: 0,
            findings: if outcome == EngineOutcome::Detected {
                vec![ClamAvFinding {
                    path: "benign-fixture.txt".to_owned(),
                    signature: "Test.Rule".to_owned(),
                }]
            } else {
                Vec::new()
            },
            issues: Vec::<ScanIssue>::new(),
        }
    }

    #[test]
    fn stale_clamav_and_missing_yara_report_unknown_not_clean() {
        let report = build_scan_report(
            "quick-1".to_owned(),
            &[],
            summary(EngineOutcome::Stale, ScanTermination::Completed),
            Vec::new(),
        );

        assert_eq!(report.status, ScanJobStatus::Partial);
        assert_eq!(report.verdict, ScanVerdict::Unknown);
        assert_eq!(report.clamav, EngineOutcome::Stale);
        assert_eq!(report.yara_x, EngineOutcome::Unavailable);
    }

    #[test]
    fn engine_detection_survives_missing_yara_coverage() {
        let report = build_scan_report(
            "quick-2".to_owned(),
            &[],
            summary(EngineOutcome::Detected, ScanTermination::Completed),
            Vec::new(),
        );

        assert_eq!(report.verdict, ScanVerdict::Detected);
        assert_eq!(report.status, ScanJobStatus::Partial);
        assert_eq!(report.detected_files, 1);
        assert_eq!(report.findings[0].signature, "Test.Rule");
    }

    #[test]
    fn cancellation_is_persisted_as_a_cancelled_state() {
        let report = build_scan_report(
            "quick-3".to_owned(),
            &[],
            summary(EngineOutcome::Error, ScanTermination::Cancelled),
            Vec::new(),
        );

        assert_eq!(report.status, ScanJobStatus::Cancelled);
        assert_eq!(report.verdict, ScanVerdict::Unknown);
    }
}
