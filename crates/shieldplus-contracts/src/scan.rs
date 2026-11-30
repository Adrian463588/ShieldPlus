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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EngineStatusState {
    Available,
    Stale,
    Unavailable,
    Error,
    NotImplemented,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub state: EngineStatusState,
    pub version: Option<String>,
    pub signature_version: Option<u32>,
    pub built_at_unix_seconds: Option<u64>,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeStatus {
    pub protection: super::CapabilityStatus,
    pub clamav: EngineStatus,
    pub yara_x: EngineStatus,
    pub windows_service: EngineStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanJobStatus {
    Running,
    Completed,
    Partial,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub job_id: String,
    pub status: ScanJobStatus,
    pub current_path: Option<String>,
    pub scanned_files: u64,
    pub skipped_files: u64,
    pub detected_files: u64,
    pub error_files: u64,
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
    pub status: ScanJobStatus,
    pub verdict: ScanVerdict,
    pub clamav: EngineOutcome,
    pub yara_x: EngineOutcome,
    pub engine_version: Option<String>,
    pub signature_version: Option<u32>,
    pub signature_built_at_unix_seconds: Option<u64>,
    pub targets: Vec<String>,
    pub scanned_files: u64,
    pub skipped_files: u64,
    pub detected_files: u64,
    pub error_files: u64,
    pub findings: Vec<ScanFinding>,
    pub issues: Vec<ScanIssue>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ApiErrorCode {
    Busy,
    EngineUnavailable,
    ScanNotRunning,
    InvalidState,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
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
