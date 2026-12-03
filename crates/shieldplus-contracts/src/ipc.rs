use serde::{Deserialize, Serialize};

use crate::{
    network::{
        DnsAction, DnsProtectionStatus, FirewallProfile, FirewallRuleDraft, FirewallRuleEntry,
        NetworkOverview,
    },
    privacy::{ParentalFilterPolicy, PrivacyOverview},
    protection::{
        BehavioralAlert, ProtectionOverview, RemovableDevice, ResourceProfile, ScanSchedule,
        UsbPolicy,
    },
    scan::{
        ApiError, ApiErrorCode, ExclusionEntry, ExclusionKind, QuarantineItem,
        RestoreConflictPolicy, RuntimeStatus, ScanDriveInfo, ScanHistoryPage, ScanProgress,
        ScanReport, ScanRequest, UpdateChannel, UpdateStatusOverview,
    },
    security_intel::{AdvancedSecurityOverview, IntegrityBaselineEntry, StaticPeInspection},
    utilities::{
        CleanupOptions, CleanupOutcome, CleanupPreview, DriverInventoryItem, HardwareMetrics,
        RecycleBinOutcome, ShredOutcome, ShredPreview, SoftwareInventoryItem, StartupItem,
        StorageAnalysis, WindowsUpdateReport,
    },
};

pub const IPC_PROTOCOL_VERSION: u16 = 1;
pub const MAX_PIPE_FRAME_BYTES: usize = 1_048_576;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipeRequest {
    pub protocol_version: u16,
    pub request_id: String,
    pub operation: ServiceOperation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipeResponse {
    pub protocol_version: u16,
    pub request_id: String,
    pub result: Result<ServiceReply, ApiError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ServiceOperation {
    GetRuntimeStatus,
    GetLastScan,
    GetActiveScan,
    GetActiveScans,
    ListScanDrives,
    GetScanHistory {
        page: u32,
    },
    GetScanReport {
        job_id: String,
    },
    ExportScanReport {
        job_id: String,
        redact_paths: bool,
    },
    StartScan {
        request: ScanRequest,
    },
    PauseScan {
        job_id: String,
    },
    ResumeScan {
        job_id: String,
    },
    CancelScan {
        job_id: String,
    },
    ListQuarantine,
    QuarantineFile {
        path: String,
        signature: String,
    },
    RestoreQuarantine {
        id: String,
        conflict_policy: RestoreConflictPolicy,
    },
    DeleteQuarantine {
        id: String,
        confirmed: bool,
    },
    ListExclusions,
    AddExclusion {
        kind: ExclusionKind,
        value: String,
        reason: String,
        expected_revision: u64,
    },
    RemoveExclusion {
        id: String,
        expected_revision: u64,
    },
    GetUpdateStatus,
    CheckUpdates,
    RunAllUpdates,
    RunFreshClamUpdate,
    InstallAppUpdate {
        version: String,
        confirmed: bool,
    },
    ImportOfflineBundle {
        bundle_path: String,
    },
    RollbackEngineGeneration {
        channel: UpdateChannel,
    },
    GetProtectionOverview,
    SetMonitoringEnabled {
        enabled: bool,
        expected_revision: u64,
    },
    TriggerMonitoringReconcile,
    SetUsbPolicy {
        policy: UsbPolicy,
    },
    ScanRemovableDevice {
        volume_id: String,
    },
    SaveSchedule {
        schedule: ScanSchedule,
    },
    DeleteSchedule {
        id: String,
    },
    SetResourceProfile {
        profile: ResourceProfile,
    },
    SetBehavioralMonitoring {
        enabled: bool,
    },
    DismissBehavioralAlert {
        id: String,
    },
    RemediateBehavioralAlert {
        id: String,
        quarantine_target: bool,
    },
    GetNetworkOverview,
    ApplyFirewallRule {
        draft: FirewallRuleDraft,
    },
    DeleteFirewallRule {
        id: String,
        expected_revision: u64,
    },
    RollbackFirewallRules,
    EnableFirewallProfile {
        profile: FirewallProfile,
    },
    SetDnsProtection {
        enabled: bool,
        apply_hosts_sinkhole: bool,
    },
    AddDnsRule {
        domain: String,
        action: DnsAction,
        category: String,
    },
    RemoveDnsRule {
        id: String,
    },
    GetPrivacyOverview,
    SetParentalPolicy {
        policy: ParentalFilterPolicy,
    },
    PreviewCleanup,
    ExecuteCleanup {
        preview_id: String,
        candidate_ids: Vec<String>,
    },
    AnalyzeStorage {
        root_path: Option<String>,
    },
    ListStartupItems,
    SetStartupItemEnabled {
        id: String,
        enabled: bool,
    },
    PreviewShred {
        paths: Vec<String>,
    },
    ExecuteShred {
        preview_id: String,
        confirmed: bool,
    },
    CheckWindowsUpdates,
    ListDrivers,
    ListActivityEvents {
        category: Option<String>,
        page: u32,
    },
    ExportActivityEvents {
        redact_paths: bool,
    },
    ListNotifications,
    MarkNotificationRead {
        id: String,
    },
    GetSettings,
    UpdateSettings {
        patch: SettingsPatch,
        expected_revision: u64,
    },
    GetDiagnostics,
    GetAdvancedSecurityOverview,
    ApproveIntegrityBaseline {
        path: String,
    },
    RemoveIntegrityBaseline {
        id: String,
    },
    CheckIntegrityBaselines,
    ConfigureCanaryDir {
        directory: Option<String>,
        enabled: bool,
    },
    InspectFileStatic {
        path: String,
    },
    PreviewCleanupWithOptions {
        options: CleanupOptions,
    },
    EmptyRecycleBin {
        confirmed: bool,
    },
    GetHardwareMetrics,
    ListInstalledSoftware,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ServiceReply {
    RuntimeStatus(Box<RuntimeStatus>),
    MaybeScanReport(Option<Box<ScanReport>>),
    ScanReport(Box<ScanReport>),
    MaybeScanProgress(Option<ScanProgress>),
    ActiveScans(Vec<ScanProgress>),
    ScanDrives(Vec<ScanDriveInfo>),
    ScanHistoryPage(ScanHistoryPage),
    ExportedText(String),
    Ack,
    QuarantineItems(Vec<QuarantineItem>),
    QuarantineItem(QuarantineItem),
    Exclusions(Vec<ExclusionEntry>),
    UpdateStatus(UpdateStatusOverview),
    AppUpdateLaunch {
        installer_path: String,
        version: String,
        sha256: String,
        note: String,
    },
    ProtectionOverview(Box<ProtectionOverview>),
    Devices(Vec<RemovableDevice>),
    Schedules(Vec<ScanSchedule>),
    BehavioralAlerts(Vec<BehavioralAlert>),
    NetworkOverview(Box<NetworkOverview>),
    FirewallRules(Vec<FirewallRuleEntry>),
    DnsStatus(DnsProtectionStatus),
    PrivacyOverview(Box<PrivacyOverview>),
    ParentalPolicy(ParentalFilterPolicy),
    CleanupPreview(CleanupPreview),
    CleanupOutcome(CleanupOutcome),
    StorageAnalysis(StorageAnalysis),
    StartupItems(Vec<StartupItem>),
    ShredPreview(ShredPreview),
    ShredOutcome(ShredOutcome),
    WindowsUpdates(WindowsUpdateReport),
    Drivers(Vec<DriverInventoryItem>),
    ActivityPage(ActivityEventsPage),
    Notifications(Vec<NotificationItem>),
    Settings(AppSettings),
    Diagnostics(DiagnosticsSnapshot),
    AdvancedSecurityOverview(Box<AdvancedSecurityOverview>),
    IntegrityBaselines(Vec<IntegrityBaselineEntry>),
    StaticPeInspection(StaticPeInspection),
    RecycleBinOutcome(RecycleBinOutcome),
    HardwareMetrics(HardwareMetrics),
    SoftwareInventory(Vec<SoftwareInventoryItem>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEvent {
    pub id: String,
    pub timestamp_unix_seconds: u64,
    pub category: String,
    pub severity: String,
    pub title: String,
    pub summary: String,
    pub correlation_id: String,
    pub redacted_details: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEventsPage {
    pub entries: Vec<ActivityEvent>,
    pub page: u32,
    pub has_more: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationItem {
    pub id: String,
    pub timestamp_unix_seconds: u64,
    pub severity: String,
    pub title: String,
    pub body: String,
    pub action_route: String,
    pub read: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: String,
    pub language: String,
    pub close_to_tray: bool,
    pub auto_quarantine: bool,
    pub usb_policy: UsbPolicy,
    pub resource_profile: ResourceProfile,
    pub smart_scan_enabled: bool,
    pub dns_protection_enabled: bool,
    pub monitoring_enabled: bool,
    pub ransomware_monitoring_enabled: bool,
    pub revision: u64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "system".to_owned(),
            language: "en".to_owned(),
            close_to_tray: true,
            auto_quarantine: false,
            usb_policy: UsbPolicy::Ask,
            resource_profile: ResourceProfile::Balanced,
            smart_scan_enabled: true,
            dns_protection_enabled: false,
            monitoring_enabled: false,
            ransomware_monitoring_enabled: false,
            revision: 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub theme: Option<String>,
    pub language: Option<String>,
    pub close_to_tray: Option<bool>,
    pub auto_quarantine: Option<bool>,
    pub usb_policy: Option<UsbPolicy>,
    pub resource_profile: Option<ResourceProfile>,
    pub smart_scan_enabled: Option<bool>,
    pub dns_protection_enabled: Option<bool>,
    pub monitoring_enabled: Option<bool>,
    pub ransomware_monitoring_enabled: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsSnapshot {
    pub service_mode: String,
    pub service_pid: Option<u32>,
    pub pipe_name: String,
    pub database_path_redacted: String,
    pub schema_version: i64,
    pub clamav_version: Option<String>,
    pub clamav_db_version: Option<u32>,
    pub yara_generation: Option<String>,
    pub recent_errors: Vec<String>,
}

/// Encodes a serializable pipe message with a 4-byte little-endian length prefix.
///
/// # Errors
/// Returns `InvalidInput` when the serialized message exceeds `MAX_PIPE_FRAME_BYTES`.
pub fn encode_pipe_frame<T: Serialize>(value: &T) -> Result<Vec<u8>, ApiError> {
    let payload = serde_json::to_vec(value).map_err(|error| ApiError {
        code: ApiErrorCode::Internal,
        message: format!("IPC encoding failed: {error}"),
    })?;
    if payload.len() > MAX_PIPE_FRAME_BYTES {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "IPC payload exceeds the 1 MiB frame limit.".to_owned(),
        });
    }
    let len = u32::try_from(payload.len()).map_err(|_| ApiError {
        code: ApiErrorCode::InvalidInput,
        message: "IPC payload size is out of bounds.".to_owned(),
    })?;
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&len.to_le_bytes());
    frame.extend_from_slice(&payload);
    Ok(frame)
}

/// Decodes and validates an incoming `PipeRequest` payload bounded to `MAX_PIPE_FRAME_BYTES`.
///
/// # Errors
/// Returns `InvalidInput` on oversized frames, malformed JSON, or unsupported protocol versions.
pub fn decode_pipe_request(bytes: &[u8]) -> Result<PipeRequest, ApiError> {
    if bytes.is_empty() || bytes.len() > MAX_PIPE_FRAME_BYTES {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "IPC request length is invalid.".to_owned(),
        });
    }
    let request: PipeRequest = serde_json::from_slice(bytes).map_err(|error| ApiError {
        code: ApiErrorCode::InvalidInput,
        message: format!("Malformed IPC request: {error}"),
    })?;
    if request.protocol_version != IPC_PROTOCOL_VERSION {
        return Err(ApiError {
            code: ApiErrorCode::Unsupported,
            message: format!(
                "Unsupported IPC protocol version {}.",
                request.protocol_version
            ),
        });
    }
    if request.request_id.is_empty() || request.request_id.len() > 64 {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "IPC request ID is missing or too long.".to_owned(),
        });
    }
    Ok(request)
}

/// Decodes a `PipeResponse` payload bounded to `MAX_PIPE_FRAME_BYTES`.
///
/// # Errors
/// Returns `InvalidInput` or `Unsupported` when the response frame is invalid.
pub fn decode_pipe_response(bytes: &[u8]) -> Result<PipeResponse, ApiError> {
    if bytes.is_empty() || bytes.len() > MAX_PIPE_FRAME_BYTES {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "IPC response length is invalid.".to_owned(),
        });
    }
    let response: PipeResponse = serde_json::from_slice(bytes).map_err(|error| ApiError {
        code: ApiErrorCode::InvalidInput,
        message: format!("Malformed IPC response: {error}"),
    })?;
    if response.protocol_version != IPC_PROTOCOL_VERSION {
        return Err(ApiError {
            code: ApiErrorCode::Unsupported,
            message: format!(
                "Unsupported IPC protocol version {}.",
                response.protocol_version
            ),
        });
    }
    Ok(response)
}
