use std::{
    path::Path,
    process::Command,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use serde::Serialize;
use shieldplus_contracts::{
    ai::{
        AssistantActionExecuteRequest, AssistantActionResult, AssistantChatRequest,
        AssistantLanguage, AssistantStreamEvent, OllamaCloudState, OllamaDiscoveryStatus,
        OllamaInstallState, OllamaModelCompatibility, OllamaPullProgress, OllamaPullRequest,
    },
    ipc::{
        ActivityEventsPage, AppSettings, DiagnosticsSnapshot, NotificationItem, ServiceOperation,
        ServiceReply, SettingsPatch,
    },
    network::{
        DnsAction, DnsProtectionStatus, FirewallAction, FirewallDirection, FirewallProfile,
        FirewallRuleDraft, FirewallRuleEntry, NetworkOverview,
    },
    privacy::{ParentalFilterPolicy, PrivacyOverview},
    protection::{BehavioralAlert, ProtectionOverview, ResourceProfile, ScanSchedule, UsbPolicy},
    scan::{
        ApiError, ApiErrorCode, ExclusionEntry, ExclusionKind, QuarantineItem,
        RestoreConflictPolicy, RuntimeStatus, ScanDriveInfo, ScanHistoryPage, ScanMode,
        ScanProgress, ScanReport, ScanRequest, UpdateChannel, UpdateStatusOverview,
    },
    security_intel::{AdvancedSecurityOverview, IntegrityBaselineEntry, StaticPeInspection},
    utilities::{
        CleanupOptions, CleanupOutcome, CleanupPreview, DriverInventoryItem, HardwareMetrics,
        RecycleBinOutcome, ShredOutcome, ShredPreview, SoftwareInventoryItem, StartupItem,
        StorageAnalysis, WindowsUpdateReport,
    },
};
use shieldplus_windows::{
    fs::{is_reparse_point, pick_native_targets},
    network::{
        ElevationOutcome, normalize_firewall_application_path, run_elevated_executable,
        sanitize_firewall_port_spec,
    },
};
use tauri::{AppHandle, Emitter, State, ipc::Channel};
use uuid::Uuid;

use crate::{
    assistant::{
        AssistantPolicyCheck, check_prompt_policy, classify_deterministic_intent, detect_language,
        execute_assistant_action,
    },
    ollama::{
        ChatStreamParams, discover_ollama_at, model_defaults_to_disable_thinking,
        probe_cloud_model_at, probe_model_capabilities, resolve_loopback_endpoint,
        stream_ollama_chat_at, stream_pull_model_at, warm_ollama_model_at,
    },
    pipe_client::{
        call_service, disconnected_runtime_status, find_service_executable,
        start_local_session_service,
    },
};

const STANDARD_TIMEOUT: Duration = Duration::from_secs(4);
const LONG_TIMEOUT: Duration = Duration::from_secs(30);

pub struct AppState {
    pending_scan_target: Mutex<Option<String>>,
    pub close_to_tray: AtomicBool,
    pub ai_active: Arc<AtomicBool>,
    pub ai_cancel: Arc<Mutex<Option<Arc<AtomicBool>>>>,
}

impl AppState {
    #[must_use]
    pub fn new(initial_scan_target: Option<String>) -> Self {
        Self {
            pending_scan_target: Mutex::new(initial_scan_target),
            close_to_tray: AtomicBool::new(true),
            ai_active: Arc::new(AtomicBool::new(false)),
            ai_cancel: Arc::new(Mutex::new(None)),
        }
    }
}

struct AiFlightGuard(Arc<AtomicBool>);

impl Drop for AiFlightGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

async fn rpc<T: Send + 'static>(
    op: ServiceOperation,
    timeout: Duration,
    extract: impl FnOnce(ServiceReply) -> Option<T> + Send + 'static,
) -> Result<T, ApiError> {
    let reply = tauri::async_runtime::spawn_blocking(move || call_service(&op, timeout))
        .await
        .map_err(|_| api_err(ApiErrorCode::Internal, "UI background task failed."))??;
    extract(reply).ok_or_else(|| api_err(ApiErrorCode::Internal, "Unexpected service reply type."))
}

fn api_err(code: ApiErrorCode, message: &str) -> ApiError {
    ApiError {
        code,
        message: message.to_owned(),
    }
}

#[tauri::command]
pub async fn get_runtime_status(state: State<'_, AppState>) -> Result<RuntimeStatus, ApiError> {
    let close_flag = state.close_to_tray.load(Ordering::Relaxed);
    let _ = close_flag;
    let res = tauri::async_runtime::spawn_blocking(|| {
        match call_service(&ServiceOperation::GetRuntimeStatus, STANDARD_TIMEOUT) {
            Ok(ServiceReply::RuntimeStatus(status)) => *status,
            _ => disconnected_runtime_status(),
        }
    })
    .await
    .map_err(|_| api_err(ApiErrorCode::Internal, "Failed reading runtime status."))?;
    Ok(res)
}

#[tauri::command]
pub async fn start_local_session() -> Result<RuntimeStatus, ApiError> {
    tauri::async_runtime::spawn_blocking(|| {
        start_local_session_service()?;
        match call_service(&ServiceOperation::GetRuntimeStatus, STANDARD_TIMEOUT)? {
            ServiceReply::RuntimeStatus(status) => Ok(*status),
            _ => Ok(disconnected_runtime_status()),
        }
    })
    .await
    .map_err(|_| api_err(ApiErrorCode::Internal, "Failed launching local service."))?
}

#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn take_pending_scan_target(state: State<'_, AppState>) -> Option<String> {
    state
        .pending_scan_target
        .lock()
        .ok()
        .and_then(|mut guard| guard.take())
}

#[tauri::command]
pub async fn get_last_scan() -> Result<Option<ScanReport>, ApiError> {
    rpc(
        ServiceOperation::GetLastScan,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::MaybeScanReport(rep) => Some(rep.map(|b| *b)),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn get_active_scan() -> Result<Option<ScanProgress>, ApiError> {
    rpc(
        ServiceOperation::GetActiveScan,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::MaybeScanProgress(p) => Some(p),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn get_active_scans() -> Result<Vec<ScanProgress>, ApiError> {
    rpc(
        ServiceOperation::GetActiveScans,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::ActiveScans(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn list_scan_drives() -> Result<Vec<ScanDriveInfo>, ApiError> {
    rpc(
        ServiceOperation::ListScanDrives,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::ScanDrives(drives) => Some(drives),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn pick_scan_targets(target_kind: String) -> Result<Vec<String>, ApiError> {
    let pick_folders = target_kind.eq_ignore_ascii_case("folder");
    tauri::async_runtime::spawn_blocking(move || pick_native_targets(pick_folders, true, false))
        .await
        .map_err(|_| api_err(ApiErrorCode::Internal, "Dialog task failed."))?
        .map_err(|e| api_err(ApiErrorCode::Internal, &format!("File picker failed: {e}")))
}

#[tauri::command]
pub async fn pick_offline_bundle() -> Result<Option<String>, ApiError> {
    tauri::async_runtime::spawn_blocking(|| pick_native_targets(false, false, true))
        .await
        .map_err(|_| api_err(ApiErrorCode::Internal, "Dialog task failed."))?
        .map(|list| list.into_iter().next())
        .map_err(|e| {
            api_err(
                ApiErrorCode::Internal,
                &format!("Archive picker failed: {e}"),
            )
        })
}

#[tauri::command]
pub async fn get_scan_history(page: u32) -> Result<ScanHistoryPage, ApiError> {
    rpc(
        ServiceOperation::GetScanHistory { page },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::ScanHistoryPage(p) => Some(p),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn get_scan_report(job_id: String) -> Result<Option<ScanReport>, ApiError> {
    rpc(
        ServiceOperation::GetScanReport { job_id },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::MaybeScanReport(rep) => Some(rep.map(|b| *b)),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn export_scan_report(job_id: String, redact_paths: bool) -> Result<String, ApiError> {
    rpc(
        ServiceOperation::ExportScanReport {
            job_id,
            redact_paths,
        },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::ExportedText(text) => Some(text),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn start_scan_job(
    app: AppHandle,
    request: ScanRequest,
    on_progress: Channel<ScanProgress>,
) -> Result<ScanProgress, ApiError> {
    let initial = tauri::async_runtime::spawn_blocking(move || {
        match call_service(&ServiceOperation::StartScan { request }, STANDARD_TIMEOUT)? {
            ServiceReply::MaybeScanProgress(Some(p)) => Ok(p),
            _ => Err(api_err(
                ApiErrorCode::Internal,
                "Unexpected StartScan reply.",
            )),
        }
    })
    .await
    .map_err(|_| api_err(ApiErrorCode::Internal, "Scan dispatch failed."))??;

    let job_id = initial.job_id.clone();
    let _ = on_progress.send(initial.clone());
    tauri::async_runtime::spawn_blocking(move || {
        let mut last_sig = String::new();
        loop {
            thread::sleep(Duration::from_millis(160));
            match call_service(&ServiceOperation::GetActiveScans, STANDARD_TIMEOUT) {
                Ok(ServiceReply::ActiveScans(list)) => {
                    if let Some(progress) = list.into_iter().find(|p| p.job_id == job_id) {
                        let sig = format!(
                            "{:?}|{}|{}|{}|{:?}|{}",
                            progress.status,
                            progress.scanned_files,
                            progress.files_discovered,
                            progress.detected_files,
                            progress.current_path,
                            progress.status_detail.as_deref().unwrap_or("")
                        );
                        if sig != last_sig {
                            last_sig = sig;
                            let _ = on_progress.send(progress);
                        }
                    } else {
                        break;
                    }
                }
                _ => break,
            }
        }
        let _ = app.emit("shieldplus://scan-finished", &job_id);
    });

    Ok(initial)
}

#[tauri::command]
pub async fn start_scan(
    request: ScanRequest,
    on_progress: Channel<ScanProgress>,
) -> Result<ScanReport, ApiError> {
    run_streaming_scan(request, on_progress).await
}

#[tauri::command]
pub async fn start_quick_scan(on_progress: Channel<ScanProgress>) -> Result<ScanReport, ApiError> {
    run_streaming_scan(
        ScanRequest {
            mode: ScanMode::Quick,
            targets: Vec::new(),
            use_smart_cache: false,
        },
        on_progress,
    )
    .await
}

async fn run_streaming_scan(
    request: ScanRequest,
    on_progress: Channel<ScanProgress>,
) -> Result<ScanReport, ApiError> {
    tauri::async_runtime::spawn_blocking(move || {
        let ServiceReply::MaybeScanProgress(Some(initial)) =
            call_service(&ServiceOperation::StartScan { request }, STANDARD_TIMEOUT)?
        else {
            return Err(api_err(
                ApiErrorCode::Internal,
                "Unexpected StartScan reply.",
            ));
        };
        let job_id = initial.job_id.clone();
        let _ = on_progress.send(initial);

        loop {
            thread::sleep(Duration::from_millis(160));
            match call_service(&ServiceOperation::GetActiveScans, STANDARD_TIMEOUT) {
                Ok(ServiceReply::ActiveScans(list)) => {
                    if let Some(progress) = list.into_iter().find(|p| p.job_id == job_id) {
                        let _ = on_progress.send(progress);
                    } else {
                        break;
                    }
                }
                Err(err) => return Err(err),
                Ok(_) => break,
            }
        }

        match call_service(
            &ServiceOperation::GetScanReport {
                job_id: job_id.clone(),
            },
            STANDARD_TIMEOUT,
        )? {
            ServiceReply::MaybeScanReport(Some(report)) => Ok(*report),
            _ => Err(api_err(
                ApiErrorCode::Internal,
                "Scan completed but final report could not be loaded.",
            )),
        }
    })
    .await
    .map_err(|_| api_err(ApiErrorCode::Internal, "Scan runner task failed."))?
}

#[tauri::command]
pub async fn pause_scan(job_id: String) -> Result<(), ApiError> {
    rpc(
        ServiceOperation::PauseScan { job_id },
        STANDARD_TIMEOUT,
        |r| matches!(r, ServiceReply::Ack).then_some(()),
    )
    .await
}

#[tauri::command]
pub async fn resume_scan(job_id: String) -> Result<(), ApiError> {
    rpc(
        ServiceOperation::ResumeScan { job_id },
        STANDARD_TIMEOUT,
        |r| matches!(r, ServiceReply::Ack).then_some(()),
    )
    .await
}

#[tauri::command]
pub async fn cancel_scan(job_id: String) -> Result<(), ApiError> {
    rpc(
        ServiceOperation::CancelScan { job_id },
        STANDARD_TIMEOUT,
        |r| matches!(r, ServiceReply::Ack).then_some(()),
    )
    .await
}

#[tauri::command]
pub async fn list_quarantine() -> Result<Vec<QuarantineItem>, ApiError> {
    rpc(
        ServiceOperation::ListQuarantine,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::QuarantineItems(items) => Some(items),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn quarantine_file(path: String, signature: String) -> Result<QuarantineItem, ApiError> {
    rpc(
        ServiceOperation::QuarantineFile { path, signature },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::QuarantineItem(item) => Some(item),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn restore_quarantine(
    id: String,
    conflict_policy: RestoreConflictPolicy,
) -> Result<QuarantineItem, ApiError> {
    rpc(
        ServiceOperation::RestoreQuarantine {
            id,
            conflict_policy,
        },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::QuarantineItem(item) => Some(item),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn delete_quarantine(id: String, confirmed: bool) -> Result<(), ApiError> {
    rpc(
        ServiceOperation::DeleteQuarantine { id, confirmed },
        STANDARD_TIMEOUT,
        |r| matches!(r, ServiceReply::Ack).then_some(()),
    )
    .await
}

#[tauri::command]
pub async fn list_exclusions() -> Result<Vec<ExclusionEntry>, ApiError> {
    rpc(
        ServiceOperation::ListExclusions,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Exclusions(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn add_exclusion(
    kind: ExclusionKind,
    value: String,
    reason: String,
    expected_revision: u64,
) -> Result<Vec<ExclusionEntry>, ApiError> {
    rpc(
        ServiceOperation::AddExclusion {
            kind,
            value,
            reason,
            expected_revision,
        },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Exclusions(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn remove_exclusion(
    id: String,
    expected_revision: u64,
) -> Result<Vec<ExclusionEntry>, ApiError> {
    rpc(
        ServiceOperation::RemoveExclusion {
            id,
            expected_revision,
        },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Exclusions(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateLaunchInfo {
    pub installer_path: String,
    pub version: String,
    pub sha256: String,
    pub note: String,
    pub launched: bool,
}

#[must_use]
pub fn is_safe_staged_installer_path(path: &Path) -> bool {
    if !path.is_absolute()
        || path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return false;
    }
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    {
        return false;
    }
    let normalized = path.to_string_lossy().to_ascii_lowercase();
    normalized.contains(r"\shieldplus\downloads\")
}

#[tauri::command]
pub async fn get_update_status() -> Result<UpdateStatusOverview, ApiError> {
    rpc(
        ServiceOperation::GetUpdateStatus,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::UpdateStatus(ov) => Some(ov),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn check_updates() -> Result<UpdateStatusOverview, ApiError> {
    rpc(ServiceOperation::CheckUpdates, LONG_TIMEOUT, |r| match r {
        ServiceReply::UpdateStatus(ov) => Some(ov),
        _ => None,
    })
    .await
}

#[tauri::command]
pub async fn run_all_updates() -> Result<UpdateStatusOverview, ApiError> {
    rpc(
        ServiceOperation::RunAllUpdates,
        Duration::from_secs(195),
        |r| match r {
            ServiceReply::UpdateStatus(ov) => Some(ov),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn install_app_update(
    version: String,
    confirmed: bool,
) -> Result<AppUpdateLaunchInfo, ApiError> {
    let reply = tauri::async_runtime::spawn_blocking(move || {
        call_service(
            &ServiceOperation::InstallAppUpdate { version, confirmed },
            Duration::from_secs(130),
        )
    })
    .await
    .map_err(|_| api_err(ApiErrorCode::Internal, "App update task failed."))??;

    let ServiceReply::AppUpdateLaunch {
        installer_path,
        version,
        sha256,
        note,
    } = reply
    else {
        return Err(api_err(
            ApiErrorCode::Internal,
            "Unexpected reply when preparing application update.",
        ));
    };

    let path = Path::new(&installer_path);
    if !is_safe_staged_installer_path(path) || !path.is_file() || is_reparse_point(path) {
        return Err(api_err(
            ApiErrorCode::InvalidInput,
            "Verified installer path failed desktop safety checks before launch.",
        ));
    }

    Command::new(path).spawn().map_err(|e| {
        api_err(
            ApiErrorCode::Internal,
            &format!("Verified installer downloaded to {installer_path} but launch failed: {e}"),
        )
    })?;

    Ok(AppUpdateLaunchInfo {
        installer_path,
        version,
        sha256,
        note,
        launched: true,
    })
}

#[tauri::command]
pub async fn run_freshclam_update() -> Result<UpdateStatusOverview, ApiError> {
    rpc(
        ServiceOperation::RunFreshClamUpdate,
        Duration::from_secs(190),
        |r| match r {
            ServiceReply::UpdateStatus(ov) => Some(ov),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn import_offline_bundle(bundle_path: String) -> Result<UpdateStatusOverview, ApiError> {
    rpc(
        ServiceOperation::ImportOfflineBundle { bundle_path },
        LONG_TIMEOUT,
        |r| match r {
            ServiceReply::UpdateStatus(ov) => Some(ov),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn rollback_engine_generation(
    channel: UpdateChannel,
) -> Result<UpdateStatusOverview, ApiError> {
    rpc(
        ServiceOperation::RollbackEngineGeneration { channel },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::UpdateStatus(ov) => Some(ov),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn get_protection_overview() -> Result<ProtectionOverview, ApiError> {
    rpc(
        ServiceOperation::GetProtectionOverview,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::ProtectionOverview(ov) => Some(*ov),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn set_monitoring_enabled(
    enabled: bool,
    expected_revision: u64,
) -> Result<ProtectionOverview, ApiError> {
    rpc(
        ServiceOperation::SetMonitoringEnabled {
            enabled,
            expected_revision,
        },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::ProtectionOverview(ov) => Some(*ov),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn trigger_monitoring_reconcile() -> Result<Option<ScanProgress>, ApiError> {
    rpc(
        ServiceOperation::TriggerMonitoringReconcile,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::MaybeScanProgress(p) => Some(p),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn set_usb_policy(policy: UsbPolicy) -> Result<AppSettings, ApiError> {
    rpc(
        ServiceOperation::SetUsbPolicy { policy },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Settings(s) => Some(s),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn scan_removable_device(volume_id: String) -> Result<Option<ScanProgress>, ApiError> {
    rpc(
        ServiceOperation::ScanRemovableDevice { volume_id },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::MaybeScanProgress(p) => Some(p),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn save_schedule(schedule: ScanSchedule) -> Result<Vec<ScanSchedule>, ApiError> {
    rpc(
        ServiceOperation::SaveSchedule { schedule },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Schedules(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn delete_schedule(id: String) -> Result<Vec<ScanSchedule>, ApiError> {
    rpc(
        ServiceOperation::DeleteSchedule { id },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Schedules(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn set_resource_profile(profile: ResourceProfile) -> Result<AppSettings, ApiError> {
    rpc(
        ServiceOperation::SetResourceProfile { profile },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Settings(s) => Some(s),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn set_behavioral_monitoring(enabled: bool) -> Result<AppSettings, ApiError> {
    rpc(
        ServiceOperation::SetBehavioralMonitoring { enabled },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Settings(s) => Some(s),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn dismiss_behavioral_alert(id: String) -> Result<Vec<BehavioralAlert>, ApiError> {
    rpc(
        ServiceOperation::DismissBehavioralAlert { id },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::BehavioralAlerts(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn remediate_behavioral_alert(
    id: String,
    quarantine_target: bool,
) -> Result<Vec<BehavioralAlert>, ApiError> {
    rpc(
        ServiceOperation::RemediateBehavioralAlert {
            id,
            quarantine_target,
        },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::BehavioralAlerts(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn get_network_overview() -> Result<NetworkOverview, ApiError> {
    rpc(
        ServiceOperation::GetNetworkOverview,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::NetworkOverview(ov) => Some(*ov),
            _ => None,
        },
    )
    .await
}

fn invoke_elevated_service(args: &[String]) -> Result<(), ApiError> {
    let Some(exe) = find_service_executable() else {
        return Err(api_err(
            ApiErrorCode::EngineUnavailable,
            "shieldplus-service.exe sidecar could not be located for elevation.",
        ));
    };
    match run_elevated_executable(&exe, args) {
        Ok(ElevationOutcome::Succeeded) => Ok(()),
        Ok(ElevationOutcome::Cancelled) => Err(api_err(
            ApiErrorCode::Unauthorized,
            "Windows UAC elevation was cancelled. No firewall or hosts changes were made.",
        )),
        Err(msg) => Err(api_err(ApiErrorCode::Unauthorized, &msg)),
    }
}

fn fetch_reconciled_network_overview() -> Result<NetworkOverview, ApiError> {
    match call_service(&ServiceOperation::GetNetworkOverview, STANDARD_TIMEOUT)? {
        ServiceReply::NetworkOverview(ov) => Ok(*ov),
        _ => Err(api_err(
            ApiErrorCode::Internal,
            "Unexpected reply when refreshing network overview.",
        )),
    }
}

#[tauri::command]
pub async fn apply_firewall_rule(
    draft: FirewallRuleDraft,
) -> Result<Vec<FirewallRuleEntry>, ApiError> {
    tauri::async_runtime::spawn_blocking(move || {
        let name = draft.name.trim().to_owned();
        if name.is_empty() {
            return Err(api_err(
                ApiErrorCode::InvalidInput,
                "Firewall rule name is required.",
            ));
        }
        let protocol = match draft.protocol.trim().to_ascii_uppercase().as_str() {
            "TCP" => "TCP".to_owned(),
            "UDP" => "UDP".to_owned(),
            _ => "ANY".to_owned(),
        };
        let port = match draft.port.as_deref() {
            Some(raw) => sanitize_firewall_port_spec(raw)
                .map_err(|msg| api_err(ApiErrorCode::InvalidInput, &msg))?,
            None => None,
        };
        if port.is_some() && protocol == "ANY" {
            return Err(api_err(
                ApiErrorCode::InvalidInput,
                "Select TCP or UDP protocol when specifying a port.",
            ));
        }

        match call_service(
            &ServiceOperation::ApplyFirewallRule {
                draft: draft.clone(),
            },
            STANDARD_TIMEOUT,
        ) {
            Ok(ServiceReply::FirewallRules(list)) => Ok(list),
            Ok(_) => Err(api_err(
                ApiErrorCode::Internal,
                "Unexpected firewall reply.",
            )),
            Err(err) if err.code == ApiErrorCode::Unauthorized => {
                let app_arg = normalize_firewall_application_path(&draft.application_path)
                    .unwrap_or_else(|| "*".to_owned());
                let dir_arg = match draft.direction {
                    FirewallDirection::Inbound => "inbound",
                    FirewallDirection::Outbound => "outbound",
                };
                let act_arg = match draft.action {
                    FirewallAction::Allow => "allow",
                    FirewallAction::Block => "block",
                };
                let prof_arg = match draft.profile {
                    FirewallProfile::Domain => "domain",
                    FirewallProfile::Private => "private",
                    FirewallProfile::Public => "public",
                    FirewallProfile::All => "all",
                };
                let mut args = vec![
                    "--elevated-firewall-apply".to_owned(),
                    "--name".to_owned(),
                    name,
                    "--app".to_owned(),
                    app_arg,
                    "--direction".to_owned(),
                    dir_arg.to_owned(),
                    "--action".to_owned(),
                    act_arg.to_owned(),
                    "--profile".to_owned(),
                    prof_arg.to_owned(),
                    "--protocol".to_owned(),
                    protocol,
                    "--enabled".to_owned(),
                    if draft.enabled { "true" } else { "false" }.to_owned(),
                ];
                if let Some(p) = port {
                    args.push("--port".to_owned());
                    args.push(p);
                }
                invoke_elevated_service(&args)?;
                Ok(fetch_reconciled_network_overview()?.rules)
            }
            Err(err) => Err(err),
        }
    })
    .await
    .map_err(|_| api_err(ApiErrorCode::Internal, "Firewall task failed."))?
}

#[tauri::command]
pub async fn delete_firewall_rule(
    id: String,
    expected_revision: u64,
) -> Result<Vec<FirewallRuleEntry>, ApiError> {
    tauri::async_runtime::spawn_blocking(move || {
        match call_service(
            &ServiceOperation::DeleteFirewallRule {
                id: id.clone(),
                expected_revision,
            },
            STANDARD_TIMEOUT,
        ) {
            Ok(ServiceReply::FirewallRules(list)) => Ok(list),
            Ok(_) => Err(api_err(
                ApiErrorCode::Internal,
                "Unexpected firewall delete reply.",
            )),
            Err(err) if err.code == ApiErrorCode::Unauthorized => {
                let ov = fetch_reconciled_network_overview()?;
                let Some(rule) = ov.rules.into_iter().find(|r| r.id == id) else {
                    return Err(api_err(
                        ApiErrorCode::InvalidInput,
                        &format!("Firewall rule '{id}' was not found."),
                    ));
                };
                invoke_elevated_service(&[
                    "--elevated-firewall-remove".to_owned(),
                    "--name".to_owned(),
                    rule.name,
                ])?;
                Ok(fetch_reconciled_network_overview()?.rules)
            }
            Err(err) => Err(err),
        }
    })
    .await
    .map_err(|_| api_err(ApiErrorCode::Internal, "Firewall delete task failed."))?
}

#[tauri::command]
pub async fn rollback_firewall_rules() -> Result<Vec<FirewallRuleEntry>, ApiError> {
    tauri::async_runtime::spawn_blocking(move || {
        match call_service(&ServiceOperation::RollbackFirewallRules, STANDARD_TIMEOUT) {
            Ok(ServiceReply::FirewallRules(list)) => Ok(list),
            Ok(_) => Err(api_err(
                ApiErrorCode::Internal,
                "Unexpected firewall rollback reply.",
            )),
            Err(err) if err.code == ApiErrorCode::Unauthorized => {
                invoke_elevated_service(&["--elevated-firewall-rollback".to_owned()])?;
                Ok(fetch_reconciled_network_overview()?.rules)
            }
            Err(err) => Err(err),
        }
    })
    .await
    .map_err(|_| api_err(ApiErrorCode::Internal, "Firewall rollback task failed."))?
}

#[tauri::command]
pub async fn enable_firewall_profile(
    profile: FirewallProfile,
) -> Result<NetworkOverview, ApiError> {
    tauri::async_runtime::spawn_blocking(move || {
        match call_service(
            &ServiceOperation::EnableFirewallProfile { profile },
            STANDARD_TIMEOUT,
        ) {
            Ok(ServiceReply::NetworkOverview(ov)) => Ok(*ov),
            Ok(_) => Err(api_err(
                ApiErrorCode::Internal,
                "Unexpected firewall profile reply.",
            )),
            Err(err) if err.code == ApiErrorCode::Unauthorized => {
                let prof_arg = match profile {
                    FirewallProfile::Domain => "domain",
                    FirewallProfile::Private => "private",
                    FirewallProfile::Public => "public",
                    FirewallProfile::All => "all",
                };
                invoke_elevated_service(&[
                    "--elevated-firewall-enable-profile".to_owned(),
                    "--profile".to_owned(),
                    prof_arg.to_owned(),
                ])?;
                fetch_reconciled_network_overview()
            }
            Err(err) => Err(err),
        }
    })
    .await
    .map_err(|_| api_err(ApiErrorCode::Internal, "Firewall profile task failed."))?
}

#[tauri::command]
pub async fn set_dns_protection(
    enabled: bool,
    apply_hosts_sinkhole: bool,
) -> Result<DnsProtectionStatus, ApiError> {
    tauri::async_runtime::spawn_blocking(move || {
        match call_service(
            &ServiceOperation::SetDnsProtection {
                enabled,
                apply_hosts_sinkhole,
            },
            STANDARD_TIMEOUT,
        ) {
            Ok(ServiceReply::DnsStatus(st)) => Ok(st),
            Ok(_) => Err(api_err(
                ApiErrorCode::Internal,
                "Unexpected DNS status reply.",
            )),
            Err(err) if err.code == ApiErrorCode::Unauthorized && apply_hosts_sinkhole => {
                let _ = call_service(
                    &ServiceOperation::SetDnsProtection {
                        enabled,
                        apply_hosts_sinkhole: false,
                    },
                    STANDARD_TIMEOUT,
                )?;
                let ov = fetch_reconciled_network_overview()?;
                let domains_csv = ov
                    .dns
                    .custom_rules
                    .iter()
                    .filter(|r| r.enabled && r.action == DnsAction::Block)
                    .map(|r| r.domain.as_str())
                    .collect::<Vec<_>>()
                    .join(",");
                let mut args = vec![
                    "--elevated-sync-hosts".to_owned(),
                    "--enabled".to_owned(),
                    if enabled { "true" } else { "false" }.to_owned(),
                ];
                if !domains_csv.is_empty() {
                    args.push("--domains".to_owned());
                    args.push(domains_csv);
                }
                invoke_elevated_service(&args)?;
                Ok(fetch_reconciled_network_overview()?.dns)
            }
            Err(err) => Err(err),
        }
    })
    .await
    .map_err(|_| api_err(ApiErrorCode::Internal, "DNS protection task failed."))?
}

#[tauri::command]
pub async fn add_dns_rule(
    domain: String,
    action: DnsAction,
    category: String,
) -> Result<DnsProtectionStatus, ApiError> {
    rpc(
        ServiceOperation::AddDnsRule {
            domain,
            action,
            category,
        },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::DnsStatus(st) => Some(st),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn remove_dns_rule(id: String) -> Result<DnsProtectionStatus, ApiError> {
    rpc(
        ServiceOperation::RemoveDnsRule { id },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::DnsStatus(st) => Some(st),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn get_privacy_overview() -> Result<PrivacyOverview, ApiError> {
    rpc(
        ServiceOperation::GetPrivacyOverview,
        LONG_TIMEOUT,
        |r| match r {
            ServiceReply::PrivacyOverview(ov) => Some(*ov),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn set_parental_policy(
    policy: ParentalFilterPolicy,
) -> Result<ParentalFilterPolicy, ApiError> {
    rpc(
        ServiceOperation::SetParentalPolicy { policy },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::ParentalPolicy(p) => Some(p),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn preview_cleanup() -> Result<CleanupPreview, ApiError> {
    rpc(
        ServiceOperation::PreviewCleanup,
        LONG_TIMEOUT,
        |r| match r {
            ServiceReply::CleanupPreview(p) => Some(p),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn execute_cleanup(
    preview_id: String,
    candidate_ids: Vec<String>,
) -> Result<CleanupOutcome, ApiError> {
    rpc(
        ServiceOperation::ExecuteCleanup {
            preview_id,
            candidate_ids,
        },
        LONG_TIMEOUT,
        |r| match r {
            ServiceReply::CleanupOutcome(o) => Some(o),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn analyze_storage(root_path: Option<String>) -> Result<StorageAnalysis, ApiError> {
    rpc(
        ServiceOperation::AnalyzeStorage { root_path },
        LONG_TIMEOUT,
        |r| match r {
            ServiceReply::StorageAnalysis(s) => Some(s),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn list_startup_items() -> Result<Vec<StartupItem>, ApiError> {
    rpc(
        ServiceOperation::ListStartupItems,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::StartupItems(items) => Some(items),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn set_startup_item_enabled(
    id: String,
    enabled: bool,
) -> Result<Vec<StartupItem>, ApiError> {
    rpc(
        ServiceOperation::SetStartupItemEnabled { id, enabled },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::StartupItems(items) => Some(items),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn preview_shred(paths: Vec<String>) -> Result<ShredPreview, ApiError> {
    rpc(
        ServiceOperation::PreviewShred { paths },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::ShredPreview(p) => Some(p),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn execute_shred(preview_id: String, confirmed: bool) -> Result<ShredOutcome, ApiError> {
    rpc(
        ServiceOperation::ExecuteShred {
            preview_id,
            confirmed,
        },
        LONG_TIMEOUT,
        |r| match r {
            ServiceReply::ShredOutcome(o) => Some(o),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn check_windows_updates() -> Result<WindowsUpdateReport, ApiError> {
    rpc(
        ServiceOperation::CheckWindowsUpdates,
        Duration::from_secs(45),
        |r| match r {
            ServiceReply::WindowsUpdates(rep) => Some(rep),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn list_drivers() -> Result<Vec<DriverInventoryItem>, ApiError> {
    rpc(ServiceOperation::ListDrivers, LONG_TIMEOUT, |r| match r {
        ServiceReply::Drivers(list) => Some(list),
        _ => None,
    })
    .await
}

#[tauri::command]
pub async fn list_activity_events(
    category: Option<String>,
    page: u32,
) -> Result<ActivityEventsPage, ApiError> {
    rpc(
        ServiceOperation::ListActivityEvents { category, page },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::ActivityPage(p) => Some(p),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn export_activity_events(redact_paths: bool) -> Result<String, ApiError> {
    rpc(
        ServiceOperation::ExportActivityEvents { redact_paths },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::ExportedText(text) => Some(text),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn list_notifications() -> Result<Vec<NotificationItem>, ApiError> {
    rpc(
        ServiceOperation::ListNotifications,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Notifications(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn mark_notification_read(id: String) -> Result<Vec<NotificationItem>, ApiError> {
    rpc(
        ServiceOperation::MarkNotificationRead { id },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Notifications(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn get_settings() -> Result<AppSettings, ApiError> {
    rpc(
        ServiceOperation::GetSettings,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Settings(s) => Some(s),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn update_settings(
    state: State<'_, AppState>,
    patch: SettingsPatch,
    expected_revision: u64,
) -> Result<AppSettings, ApiError> {
    if let Some(close_flag) = patch.close_to_tray {
        state.close_to_tray.store(close_flag, Ordering::Relaxed);
    }
    rpc(
        ServiceOperation::UpdateSettings {
            patch,
            expected_revision,
        },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Settings(s) => Some(s),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn get_diagnostics() -> Result<DiagnosticsSnapshot, ApiError> {
    rpc(
        ServiceOperation::GetDiagnostics,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::Diagnostics(d) => Some(d),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn get_advanced_security_overview() -> Result<AdvancedSecurityOverview, ApiError> {
    rpc(
        ServiceOperation::GetAdvancedSecurityOverview,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::AdvancedSecurityOverview(ov) => Some(*ov),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn approve_integrity_baseline(
    path: String,
) -> Result<Vec<IntegrityBaselineEntry>, ApiError> {
    rpc(
        ServiceOperation::ApproveIntegrityBaseline { path },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::IntegrityBaselines(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn remove_integrity_baseline(
    id: String,
) -> Result<Vec<IntegrityBaselineEntry>, ApiError> {
    rpc(
        ServiceOperation::RemoveIntegrityBaseline { id },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::IntegrityBaselines(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn check_integrity_baselines() -> Result<Vec<IntegrityBaselineEntry>, ApiError> {
    rpc(
        ServiceOperation::CheckIntegrityBaselines,
        LONG_TIMEOUT,
        |r| match r {
            ServiceReply::IntegrityBaselines(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn configure_canary_dir(
    directory: Option<String>,
    enabled: bool,
) -> Result<AdvancedSecurityOverview, ApiError> {
    rpc(
        ServiceOperation::ConfigureCanaryDir { directory, enabled },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::AdvancedSecurityOverview(ov) => Some(*ov),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn inspect_file_static(path: String) -> Result<StaticPeInspection, ApiError> {
    rpc(
        ServiceOperation::InspectFileStatic { path },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::StaticPeInspection(info) => Some(info),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn preview_cleanup_with_options(
    options: CleanupOptions,
) -> Result<CleanupPreview, ApiError> {
    rpc(
        ServiceOperation::PreviewCleanupWithOptions { options },
        LONG_TIMEOUT,
        |r| match r {
            ServiceReply::CleanupPreview(p) => Some(p),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn empty_recycle_bin(confirmed: bool) -> Result<RecycleBinOutcome, ApiError> {
    rpc(
        ServiceOperation::EmptyRecycleBin { confirmed },
        LONG_TIMEOUT,
        |r| match r {
            ServiceReply::RecycleBinOutcome(o) => Some(o),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn get_hardware_metrics() -> Result<HardwareMetrics, ApiError> {
    rpc(
        ServiceOperation::GetHardwareMetrics,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::HardwareMetrics(m) => Some(m),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn list_installed_software() -> Result<Vec<SoftwareInventoryItem>, ApiError> {
    rpc(
        ServiceOperation::ListInstalledSoftware,
        LONG_TIMEOUT,
        |r| match r {
            ServiceReply::SoftwareInventory(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn ollama_discover(cloud_enabled: bool) -> Result<OllamaDiscoveryStatus, ApiError> {
    let endpoint = resolve_loopback_endpoint(None)?;
    Ok(discover_ollama_at(&endpoint, cloud_enabled).await)
}

#[tauri::command]
pub async fn ollama_warm_model(model: String) -> Result<(), ApiError> {
    let endpoint = resolve_loopback_endpoint(None)?;
    warm_ollama_model_at(&endpoint, &model).await
}

#[tauri::command]
pub async fn ollama_probe_cloud(
    model: String,
    allow_cloud: bool,
) -> Result<(OllamaCloudState, String), ApiError> {
    let endpoint = resolve_loopback_endpoint(None)?;
    Ok(probe_cloud_model_at(&endpoint, &model, allow_cloud).await)
}

#[tauri::command]
pub async fn ollama_pull_model(
    state: State<'_, AppState>,
    request: OllamaPullRequest,
    on_progress: Channel<OllamaPullProgress>,
) -> Result<(), ApiError> {
    if state
        .ai_active
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Err(api_err(
            ApiErrorCode::Busy,
            "Another AI operation or download is already active.",
        ));
    }
    let _flight = AiFlightGuard(Arc::clone(&state.ai_active));
    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut guard) = state.ai_cancel.lock() {
        *guard = Some(Arc::clone(&cancel));
    }
    let endpoint = resolve_loopback_endpoint(None)?;
    stream_pull_model_at(&endpoint, &request, &cancel, |prog| {
        let _ = on_progress.send(prog);
    })
    .await
}

#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn ollama_cancel_active(state: State<'_, AppState>) {
    if let Ok(guard) = state.ai_cancel.lock()
        && let Some(token) = guard.as_ref()
    {
        token.store(true, Ordering::Relaxed);
    }
}

#[tauri::command]
#[allow(clippy::too_many_lines)]
pub async fn assistant_chat(
    state: State<'_, AppState>,
    request: AssistantChatRequest,
    on_event: Channel<AssistantStreamEvent>,
) -> Result<AssistantStreamEvent, ApiError> {
    let session_id = format!("ai-{}", Uuid::new_v4());
    let lang = detect_language(&request.message, request.language);

    if let AssistantPolicyCheck::Blocked(reason) = check_prompt_policy(&request.message) {
        let blocked = AssistantStreamEvent {
            session_id,
            token_delta: Some(reason.clone()),
            done: true,
            proposed_action: None,
            fallback_notice: None,
            policy_blocked_reason: Some(reason),
            latency_ms: Some(0),
            used_model: None,
            used_cloud: false,
        };
        let _ = on_event.send(blocked.clone());
        return Ok(blocked);
    }

    if state
        .ai_active
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Err(api_err(
            ApiErrorCode::Busy,
            "An AI request is already active. Wait for completion or cancel it.",
        ));
    }
    let _flight = AiFlightGuard(Arc::clone(&state.ai_active));
    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut guard) = state.ai_cancel.lock() {
        *guard = Some(Arc::clone(&cancel));
    }

    let deterministic = classify_deterministic_intent(&request.message, Some(lang));
    let endpoint = resolve_loopback_endpoint(None)?;
    let discovery = discover_ollama_at(&endpoint, request.allow_cloud).await;

    if discovery.install_state != OllamaInstallState::Healthy {
        let notice = match lang {
            AssistantLanguage::Id => {
                "Ollama tidak berjalan di latar belakang. Menggunakan pencocokan perintah aman lokal ShieldPlus."
            }
            AssistantLanguage::En => {
                "Ollama is not running on localhost. Using ShieldPlus local safe intent matching."
            }
        };
        let reply_text = if let Some(ref prop) = deterministic {
            prop.summary.clone()
        } else {
            match lang {
                AssistantLanguage::Id => "Nyalakan Ollama di Windows untuk percakapan AI lokal, atau ketik perintah cepat seperti 'Pindai cepat' atau 'Bersihkan file sementara'.".to_owned(),
                AssistantLanguage::En => "Start Ollama on Windows for local AI conversation, or ask directly for actions like 'Quick scan', 'Preview cleanup', or 'Hardware telemetry'.".to_owned(),
            }
        };
        let ev = AssistantStreamEvent {
            session_id,
            token_delta: Some(reply_text),
            done: true,
            proposed_action: deterministic,
            fallback_notice: Some(notice.to_owned()),
            policy_blocked_reason: None,
            latency_ms: Some(0),
            used_model: None,
            used_cloud: false,
        };
        let _ = on_event.send(ev.clone());
        return Ok(ev);
    }

    let requested_model = request
        .model
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let model_exists = |name: &str| {
        discovery.local_models.iter().any(|m| m.name == name)
            || discovery.cloud_models.iter().any(|m| m.name == name)
    };
    let chosen_model = requested_model
        .filter(|m| model_exists(m))
        .map(str::to_owned)
        .or(discovery.active_model.clone())
        .unwrap_or_else(|| discovery.recommended_default_model.clone());

    let cloud_entry = discovery
        .cloud_models
        .iter()
        .find(|m| m.name == chosen_model);
    let is_cloud = cloud_entry.is_some()
        || chosen_model.ends_with(":cloud")
        || chosen_model.contains("-cloud");
    if is_cloud && !request.allow_cloud {
        let reason = "Cloud models are opt-in only. Enable Cloud AI mode in Settings to ask cloud models for chat guidance.".to_owned();
        let blocked = AssistantStreamEvent {
            session_id,
            token_delta: Some(reason.clone()),
            done: true,
            proposed_action: None,
            fallback_notice: None,
            policy_blocked_reason: Some(reason),
            latency_ms: Some(0),
            used_model: Some(chosen_model),
            used_cloud: false,
        };
        let _ = on_event.send(blocked.clone());
        return Ok(blocked);
    }

    let local_info = discovery
        .local_models
        .iter()
        .find(|m| m.name == chosen_model);
    let mut model_caps = local_info
        .map(|m| m.capabilities.clone())
        .or_else(|| cloud_entry.map(|m| m.capabilities.clone()))
        .unwrap_or_default();
    if model_caps.is_empty() && !is_cloud {
        model_caps = probe_model_capabilities(&endpoint, &chosen_model).await;
    }
    let allow_tools = !is_cloud
        && if model_caps.is_empty() {
            local_info
                .is_some_and(|m| m.compatibility != OllamaModelCompatibility::NoToolCallingWarning)
        } else {
            model_caps.iter().any(|c| c == "tools")
        };
    let disable_thinking = model_defaults_to_disable_thinking(&chosen_model, &model_caps);

    let emit_delta = |delta: &str| {
        let _ = on_event.send(AssistantStreamEvent {
            session_id: session_id.clone(),
            token_delta: Some(delta.to_owned()),
            done: false,
            proposed_action: None,
            fallback_notice: None,
            policy_blocked_reason: None,
            latency_ms: None,
            used_model: Some(chosen_model.clone()),
            used_cloud: is_cloud,
        });
    };

    let mut fallback_notice = None;
    let stream_res = stream_ollama_chat_at(
        &ChatStreamParams {
            endpoint: &endpoint,
            model: &chosen_model,
            user_message: &request.message,
            language: lang,
            max_context_tokens: request.max_context_tokens.unwrap_or(3072),
            allow_tools,
            disable_thinking,
            recent_turns: &request.recent_turns,
            cancel: &cancel,
        },
        emit_delta,
    )
    .await;

    let (proposed_action, latency_ms, extra_delta) = match stream_res {
        Ok(mut outcome) => {
            if outcome.full_text.trim().is_empty()
                && outcome.proposed_action.is_none()
                && deterministic.is_none()
                && allow_tools
                && let Ok(plain) = stream_ollama_chat_at(
                    &ChatStreamParams {
                        endpoint: &endpoint,
                        model: &chosen_model,
                        user_message: &request.message,
                        language: lang,
                        max_context_tokens: request.max_context_tokens.unwrap_or(3072),
                        allow_tools: false,
                        disable_thinking,
                        recent_turns: &request.recent_turns,
                        cancel: &cancel,
                    },
                    emit_delta,
                )
                .await
            {
                outcome.latency_ms = outcome.latency_ms.saturating_add(plain.latency_ms);
                outcome.full_text = plain.full_text;
            }

            let action = deterministic.or(outcome.proposed_action);
            let fallback_text = outcome.full_text.trim().is_empty().then(|| {
                action.as_ref().map_or_else(
                    || match lang {
                        AssistantLanguage::Id => {
                            "Maaf, saya belum menerima jawaban teks dari model. Silakan coba kirim ulang pertanyaan Anda."
                                .to_owned()
                        }
                        AssistantLanguage::En => {
                            "No text reply was returned by the model. Please try rephrasing or resending your request."
                                .to_owned()
                        }
                    },
                    |a| a.summary.clone(),
                )
            });
            (action, Some(outcome.latency_ms), fallback_text)
        }
        Err(err) => {
            if let Some(prop) = deterministic {
                fallback_notice = Some(format!(
                    "Model stream degraded ({}); using deterministic intent card.",
                    err.message
                ));
                (Some(prop.clone()), Some(0), Some(prop.summary))
            } else {
                return Err(err);
            }
        }
    };

    let mut policy_blocked_reason = None;
    let final_action = match proposed_action {
        Some(prop) if is_cloud && prop.blocked_in_cloud_mode => {
            policy_blocked_reason = Some(
                "Cloud model mode cannot execute scans or system mutations; switch to a local Ollama model like gemma4:e2b."
                    .to_owned(),
            );
            None
        }
        other => other,
    };

    let final_event = AssistantStreamEvent {
        session_id,
        token_delta: extra_delta,
        done: true,
        proposed_action: final_action,
        fallback_notice,
        policy_blocked_reason,
        latency_ms,
        used_model: Some(chosen_model),
        used_cloud: is_cloud,
    };
    let _ = on_event.send(final_event.clone());
    Ok(final_event)
}

#[tauri::command]
pub async fn assistant_execute_action(
    request: AssistantActionExecuteRequest,
    cloud_active: bool,
) -> Result<AssistantActionResult, ApiError> {
    tauri::async_runtime::spawn_blocking(move || execute_assistant_action(&request, cloud_active))
        .await
        .map_err(|_| api_err(ApiErrorCode::Internal, "Assistant action executor failed."))?
}

#[cfg(test)]
mod tests {
    use super::is_safe_staged_installer_path;
    use std::path::Path;

    #[test]
    fn validates_staged_installer_paths_strictly() {
        assert!(is_safe_staged_installer_path(Path::new(
            r"C:\ProgramData\ShieldPlus\downloads\ShieldPlus_0.1.0-alpha.3_x64-setup.exe"
        )));
        assert!(!is_safe_staged_installer_path(Path::new(
            r"C:\ProgramData\ShieldPlus\downloads\..\evil.exe"
        )));
        assert!(!is_safe_staged_installer_path(Path::new(
            r"C:\Temp\ShieldPlus_0.1.0-alpha.3_x64-setup.exe"
        )));
        assert!(!is_safe_staged_installer_path(Path::new(
            r"C:\ProgramData\ShieldPlus\downloads\script.ps1"
        )));
    }
}
