use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EngineOutcome {
    Clean,
    Detected,
    Partial,
    Stale,
    Unavailable,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanVerdict {
    Clean,
    Detected,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanMode {
    #[default]
    Quick,
    Full,
    Custom,
    Smart,
    Removable,
    Scheduled,
    Realtime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EngineStatusState {
    Available,
    Stale,
    Unavailable,
    Error,
    NotImplemented,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub state: EngineStatusState,
    pub version: Option<String>,
    pub signature_version: Option<u32>,
    pub built_at_unix_seconds: Option<u64>,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeStatus {
    pub protection: super::CapabilityStatus,
    pub clamav: EngineStatus,
    pub yara_x: EngineStatus,
    pub windows_service: EngineStatus,
    #[serde(default)]
    pub service_connection: super::protection::ServiceConnectionState,
    #[serde(default)]
    pub monitoring_active: bool,
    #[serde(default)]
    pub usb_protection_ready: bool,
    #[serde(default)]
    pub firewall_active: Option<bool>,
    #[serde(default)]
    pub resource_profile: super::protection::ResourceProfile,
    #[serde(default)]
    pub service_version: Option<String>,
    #[serde(default)]
    pub service_elevated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanJobStatus {
    Queued,
    Preparing,
    Running,
    Pausing,
    Paused,
    Resuming,
    Cancelling,
    Completed,
    Partial,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub job_id: String,
    pub status: ScanJobStatus,
    #[serde(default)]
    pub mode: ScanMode,
    pub current_path: Option<String>,
    pub scanned_files: u64,
    pub skipped_files: u64,
    pub detected_files: u64,
    pub error_files: u64,
    #[serde(default)]
    pub cached_files: u64,
    #[serde(default)]
    pub total_files: Option<u64>,
    #[serde(default)]
    pub status_detail: Option<String>,
    #[serde(default)]
    pub files_discovered: u64,
    #[serde(default)]
    pub files_analyzed: u64,
    #[serde(default)]
    pub quarantined_files: u64,
    #[serde(default)]
    pub failed_quarantines: u64,
    #[serde(default)]
    pub started_at_unix_seconds: u64,
    #[serde(default)]
    pub targets: Vec<String>,
    #[serde(default)]
    pub engine_label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanEngine {
    ClamAv,
    YaraX,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanFinding {
    pub engine: ScanEngine,
    pub path: String,
    pub signature: String,
    #[serde(default)]
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanIssueKind {
    Skipped,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanIssue {
    pub kind: ScanIssueKind,
    pub path: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub job_id: String,
    #[serde(default)]
    pub mode: ScanMode,
    pub status: ScanJobStatus,
    pub verdict: ScanVerdict,
    pub clamav: EngineOutcome,
    pub yara_x: EngineOutcome,
    pub engine_version: Option<String>,
    pub signature_version: Option<u32>,
    pub signature_built_at_unix_seconds: Option<u64>,
    #[serde(default)]
    pub yara_generation: Option<String>,
    pub targets: Vec<String>,
    pub scanned_files: u64,
    pub skipped_files: u64,
    pub detected_files: u64,
    pub error_files: u64,
    #[serde(default)]
    pub cached_files: u64,
    #[serde(default)]
    pub files_analyzed: u64,
    #[serde(default)]
    pub quarantined_files: u64,
    #[serde(default)]
    pub failed_quarantines: u64,
    #[serde(default)]
    pub started_at_unix_seconds: u64,
    #[serde(default)]
    pub ended_at_unix_seconds: u64,
    pub findings: Vec<ScanFinding>,
    pub issues: Vec<ScanIssue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanDriveInfo {
    pub root_path: String,
    pub label: String,
    pub drive_kind: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRequest {
    pub mode: ScanMode,
    #[serde(default)]
    pub targets: Vec<String>,
    #[serde(default)]
    pub use_smart_cache: bool,
}

pub const SCAN_HISTORY_PAGE_SIZE: u32 = 25;
pub const SCAN_HISTORY_MAX_PAGE: u32 = 10_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanHistoryEntry {
    pub job_id: String,
    pub mode: String,
    pub status: ScanJobStatus,
    pub ended_at_unix_seconds: u64,
    pub scanned_files: u64,
    pub skipped_files: u64,
    pub detected_files: u64,
    pub error_files: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanHistoryPage {
    pub entries: Vec<ScanHistoryEntry>,
    pub page: u32,
    pub has_more: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QuarantineState {
    Pending,
    Isolated,
    Restored,
    Deleted,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuarantineItem {
    pub id: String,
    pub vault_id: String,
    pub original_path: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub engine: ScanEngine,
    pub signature: String,
    pub state: QuarantineState,
    pub created_at_unix_seconds: u64,
    pub restored_at_unix_seconds: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RestoreConflictPolicy {
    FailIfExists,
    RenameWithSuffix,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExclusionKind {
    Path,
    FolderTree,
    Sha256,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExclusionEntry {
    pub id: String,
    pub kind: ExclusionKind,
    pub value: String,
    pub reason: String,
    pub actor: String,
    pub revision: u64,
    pub created_at_unix_seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateChannel {
    ClamAv,
    ClamAvEngine,
    YaraRules,
    ThreatFeed,
    VulnerabilityFeed,
    Application,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChannelCheckState {
    #[default]
    NeverChecked,
    Checking,
    UpToDate,
    UpdateAvailable,
    Downloading,
    Verifying,
    Installing,
    Reloading,
    RestartRequired,
    UpdateCompleted,
    CheckFailed,
    UpdateFailed,
    Offline,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateChannelStatus {
    pub channel: UpdateChannel,
    pub display_name: String,
    pub installed_version: Option<String>,
    pub latest_version: Option<String>,
    pub last_checked_unix_seconds: Option<u64>,
    pub last_installed_unix_seconds: Option<u64>,
    pub state: ChannelCheckState,
    pub source: String,
    pub verification_status: String,
    pub available_size_bytes: Option<u64>,
    pub release_notes: Option<String>,
    pub download_url: Option<String>,
    pub expected_sha256: Option<String>,
    pub error_message: Option<String>,
    #[serde(default)]
    pub rollback_available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateGeneration {
    pub id: String,
    pub channel: UpdateChannel,
    pub version: String,
    pub signature_version: Option<u32>,
    pub source: String,
    pub manifest_hash: String,
    pub verified_at_unix_seconds: u64,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateJobSummary {
    pub id: String,
    pub channel: UpdateChannel,
    pub version: String,
    pub state: String,
    pub message: String,
    pub reboot_required: bool,
    pub timestamp_unix_seconds: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatusOverview {
    pub generations: Vec<UpdateGeneration>,
    pub recent_jobs: Vec<UpdateJobSummary>,
    pub freshclam_available: bool,
    pub offline_mode_note: String,
    #[serde(default)]
    pub channels: Vec<UpdateChannelStatus>,
    #[serde(default)]
    pub overall_state: ChannelCheckState,
    #[serde(default)]
    pub last_checked_unix_seconds: Option<u64>,
    #[serde(default)]
    pub app_version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ApiErrorCode {
    Unauthorized,
    InvalidInput,
    Unsupported,
    Conflict,
    Busy,
    EngineUnavailable,
    PartialCoverage,
    Timeout,
    ScanNotRunning,
    InvalidState,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiError {
    pub code: ApiErrorCode,
    pub message: String,
}

#[must_use]
pub const fn aggregate_verdict(
    clamav: EngineOutcome,
    yara_x: EngineOutcome,
    skipped_files: u64,
    error_files: u64,
) -> ScanVerdict {
    if matches!(clamav, EngineOutcome::Detected) || matches!(yara_x, EngineOutcome::Detected) {
        ScanVerdict::Detected
    } else if matches!(clamav, EngineOutcome::Clean)
        && matches!(yara_x, EngineOutcome::Clean)
        && skipped_files == 0
        && error_files == 0
    {
        ScanVerdict::Clean
    } else {
        ScanVerdict::Unknown
    }
}
