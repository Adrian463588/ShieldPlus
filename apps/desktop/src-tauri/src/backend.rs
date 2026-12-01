use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use shieldplus_contracts::{
    ipc::{
        ActivityEventsPage, AppSettings, DiagnosticsSnapshot, NotificationItem, ServiceOperation,
        ServiceReply, SettingsPatch,
    },
    network::{
        DnsAction, DnsProtectionStatus, FirewallRuleDraft, FirewallRuleEntry, NetworkOverview,
    },
    privacy::{ParentalFilterPolicy, PrivacyOverview},
    protection::{BehavioralAlert, ProtectionOverview, ResourceProfile, ScanSchedule, UsbPolicy},
    scan::{
        ApiError, ApiErrorCode, ExclusionEntry, ExclusionKind, QuarantineItem,
        RestoreConflictPolicy, RuntimeStatus, ScanHistoryPage, ScanMode, ScanProgress, ScanReport,
        ScanRequest, UpdateChannel, UpdateStatusOverview,
    },
    utilities::{
        CleanupOutcome, CleanupPreview, DriverInventoryItem, ShredOutcome, ShredPreview,
        StartupItem, StorageAnalysis, WindowsUpdateReport,
    },
};
use tauri::{State, ipc::Channel};

use crate::pipe_client::{call_service, disconnected_runtime_status, start_local_session_service};

const STANDARD_TIMEOUT: Duration = Duration::from_secs(4);
const LONG_TIMEOUT: Duration = Duration::from_secs(30);

pub struct AppState {
    pending_scan_target: Mutex<Option<String>>,
    pub close_to_tray: AtomicBool,
}

impl AppState {
    #[must_use]
    pub fn new(initial_scan_target: Option<String>) -> Self {
        Self {
            pending_scan_target: Mutex::new(initial_scan_target),
            close_to_tray: AtomicBool::new(true),
        }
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
            match call_service(&ServiceOperation::GetActiveScan, STANDARD_TIMEOUT) {
                Ok(ServiceReply::MaybeScanProgress(Some(progress)))
                    if progress.job_id == job_id =>
                {
                    let _ = on_progress.send(progress);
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

#[tauri::command]
pub async fn apply_firewall_rule(
    draft: FirewallRuleDraft,
) -> Result<Vec<FirewallRuleEntry>, ApiError> {
    rpc(
        ServiceOperation::ApplyFirewallRule { draft },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::FirewallRules(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn delete_firewall_rule(
    id: String,
    expected_revision: u64,
) -> Result<Vec<FirewallRuleEntry>, ApiError> {
    rpc(
        ServiceOperation::DeleteFirewallRule {
            id,
            expected_revision,
        },
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::FirewallRules(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn rollback_firewall_rules() -> Result<Vec<FirewallRuleEntry>, ApiError> {
    rpc(
        ServiceOperation::RollbackFirewallRules,
        STANDARD_TIMEOUT,
        |r| match r {
            ServiceReply::FirewallRules(list) => Some(list),
            _ => None,
        },
    )
    .await
}

#[tauri::command]
pub async fn set_dns_protection(
    enabled: bool,
    apply_hosts_sinkhole: bool,
) -> Result<DnsProtectionStatus, ApiError> {
    rpc(
        ServiceOperation::SetDnsProtection {
            enabled,
            apply_hosts_sinkhole,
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
